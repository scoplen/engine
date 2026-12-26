// SPDX-License-Identifier: Apache-2.0
//! Explicit Local workspace writes for a first connection without a graphical client.

use scoplen_client_core::{
    connection::{CredentialMaterial, MAX_SSH_INPUT, cli, private_key_passphrase_required},
    inventory::{HostSource, Inventory, NewHost, SignIn},
    local_data::{LocalData, Status},
    local_key::STORE_FILE,
    profiles::OpenSshExportProfile,
};
use scoplen_crypto::SecretVec;
use serde_json::json;
use std::{
    collections::VecDeque,
    ffi::OsString,
    fs::{self, File},
    io::{self, IsTerminal as _, Read, Write},
    path::{Path, PathBuf},
};
use zeroize::Zeroizing;

use super::{Failure, argument, data_directory, default_profile, passphrase};

enum Action {
    Init,
    Add {
        name: Option<String>,
        address: String,
        port: Option<u16>,
        username: String,
        source: Source,
    },
    Trust {
        target: String,
        fingerprint: String,
    },
}

enum Source {
    Key(PathBuf),
    Password,
}

struct Options {
    action: Action,
    passphrase: Option<PathBuf>,
    json: bool,
}

fn value(args: &mut VecDeque<OsString>) -> Result<OsString, Failure> {
    let word = argument(args)?;
    if word.to_string_lossy().starts_with("--") {
        return Err(Failure::usage("Expected an option value."));
    }
    Ok(word)
}

fn text(args: &mut VecDeque<OsString>) -> Result<String, Failure> {
    value(args)?
        .into_string()
        .ok()
        .filter(|s| s.trim() == s && !s.chars().any(char::is_control))
        .ok_or_else(|| Failure::usage("Use plain text without surrounding whitespace."))
}

fn parse(mut args: VecDeque<OsString>, default: Option<OsString>) -> Result<Options, Failure> {
    let command = match argument(&mut args)?.to_str() {
        Some("init") => "init",
        Some("host") => match argument(&mut args)?.to_str() {
            Some("trust") => "trust",
            Some("add") => "add",
            _ => return Err(Failure::usage("Expected host add or host trust.")),
        },
        _ => return Err(Failure::usage("Expected init or host.")),
    };
    let target = (command == "trust").then(|| text(&mut args)).transpose()?;
    let (mut name, mut address, mut username, mut port) = (None, None, None, None);
    let (mut fingerprint, mut source, mut passphrase) = (None, None, None);
    let (mut local, mut json) = (false, false);
    let add = command == "add";
    while let Some(flag) = args.pop_front() {
        match flag.to_str() {
            Some("--json") if !json => json = true,
            Some("--profile") if !local => {
                if value(&mut args)? != "local" {
                    return Err(Failure::usage("Setup commands write only Local."));
                }
                local = true;
            }
            Some("--passphrase-file") if passphrase.is_none() => {
                passphrase = Some(value(&mut args)?.into());
            }
            Some("--name") if add && name.is_none() => name = Some(text(&mut args)?),
            Some("--address") if add && address.is_none() => address = Some(text(&mut args)?),
            Some("--user") if add && username.is_none() => username = Some(text(&mut args)?),
            Some("--port") if add && port.is_none() => {
                port = Some(cli::parse_port(&text(&mut args)?).map_err(Failure::usage)?);
            }
            Some("--identity-file") if add && source.is_none() => {
                source = Some(Source::Key(value(&mut args)?.into()));
            }
            Some("--password-stdin") if add && source.is_none() => source = Some(Source::Password),
            Some("--fingerprint") if target.is_some() && fingerprint.is_none() => {
                fingerprint = Some(text(&mut args)?);
            }
            _ => return Err(Failure::usage("Unknown or conflicting option. See sssh --help.")),
        }
    }
    if !local && default_profile(default)?.is_some() {
        return Err(Failure::usage("Setup commands write only Local. Specify --profile local."));
    }
    let action = if add {
        Action::Add {
            name,
            address: address.ok_or_else(|| Failure::usage("Specify --address <host>."))?,
            port,
            username: username.ok_or_else(|| Failure::usage("Specify --user <user>."))?,
            source: source.ok_or_else(|| {
                Failure::usage("Choose --identity-file <path> or --password-stdin.")
            })?,
        }
    } else if let Some(target) = target {
        Action::Trust {
            target,
            fingerprint: fingerprint.ok_or_else(|| {
                Failure::usage(
                    "Specify the independently verified --fingerprint SHA256:<expected>.",
                )
            })?,
        }
    } else {
        Action::Init
    };
    Ok(Options { action, passphrase, json })
}

fn read_secret(input: impl Read) -> Result<Zeroizing<String>, Failure> {
    let mut bytes = Zeroizing::new(Vec::new());
    input.take(MAX_SSH_INPUT as u64 + 1).read_to_end(&mut bytes)?;
    std::str::from_utf8(&bytes)
        .ok()
        .filter(|s| !s.is_empty() && s.len() <= MAX_SSH_INPUT)
        .map(|s| Zeroizing::new(s.to_owned()))
        .ok_or_else(|| Failure::operation("Use nonempty UTF-8 input of at most 64 KiB."))
}

fn sign_in(source: Source) -> Result<SignIn, Failure> {
    match source {
        Source::Password => {
            let stdin = io::stdin();
            if stdin.is_terminal() {
                return Err(Failure::usage("Pipe the password from a secret manager."));
            }
            let mut password = read_secret(stdin.lock())?;
            Ok(SignIn::Password { password: std::mem::take(&mut password) })
        }
        Source::Key(path) => {
            let file = File::open(path).map_err(|_| Failure::operation("Cannot open SSH key."))?;
            let mut key = read_secret(file)?;
            let material = CredentialMaterial::PrivateKey(SecretVec::new(key.as_bytes().to_vec()));
            match private_key_passphrase_required(&material) {
                Ok(false) => Ok(SignIn::KeyText { key: std::mem::take(&mut key) }),
                Ok(true) => Err(Failure::operation("This SSH key requires an interactive prompt.")),
                Err(_) => Err(Failure::operation("Invalid or unsupported SSH private key.")),
            }
        }
    }
}

fn open_local(dir: &Path, init: bool, secret: Option<&str>) -> Result<LocalData, Failure> {
    let unreadable = || Failure::operation("Cannot open Local. Check the data directory and key.");
    let fresh = match fs::symlink_metadata(dir.join(STORE_FILE)) {
        Ok(meta) if meta.is_file() && meta.len() != 0 => false,
        Err(err) if err.kind() == io::ErrorKind::NotFound && init => true,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Err(Failure::operation("Local is missing. Run sssh init first."));
        }
        _ => return Err(unreadable()),
    };
    // Verify this is a current Local catalog, including the legacy Personal binding check.
    // Do not silently migrate or adopt another store when opening it for a CLI write.
    if !fresh {
        OpenSshExportProfile::open(dir, None, None, secret).map_err(Failure::operation)?;
    }
    let data = LocalData::start(dir, scoplen_client_platform::keystore::local_key_store(dir))
        .map_err(|_| unreadable())?;
    let required = || Failure::operation("Local requires --passphrase-file <path>.");
    match data.status() {
        Status::Open { .. } => {
            if let Some(value) = secret {
                if !fresh {
                    return Err(Failure::operation("This Local workspace has no passphrase."));
                }
                data.set_passphrase(value).map_err(|_| {
                    Failure::operation("Local was created, but setting its passphrase failed.")
                })?;
            }
        }
        Status::NeedsPassphrase { .. } => {
            data.unlock(secret.ok_or_else(required)?).map_err(|_| unreadable())?;
        }
        Status::NeedsNewPassphrase if fresh => {
            data.create(secret.ok_or_else(required)?).map_err(|_| unreadable())?;
        }
        _ => return Err(unreadable()),
    }
    Ok(data)
}

pub(super) fn run(args: VecDeque<OsString>) -> Result<u8, Failure> {
    let options = parse(args, std::env::var_os("SPL_CLI_PROFILE"))?;
    #[cfg(target_os = "macos")]
    let _prompts = if io::stdin().is_terminal() && io::stdout().is_terminal() {
        None
    } else {
        scoplen_client_platform::keystore::suppress_keychain_prompts()
            .map_err(|_| Failure::operation("Could not disable Keychain prompts."))?
    };
    let dir = data_directory()?;
    let init = matches!(options.action, Action::Init);
    let password = passphrase(options.passphrase.as_deref())?;
    if init {
        fs::create_dir_all(&dir)?;
    } else if !dir.is_dir() {
        return Err(Failure::operation("Local is missing. Run sssh init first."));
    }
    let lock = File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join(".workspace.lock"))?;
    lock.try_lock().map_err(|_| {
        Failure::operation("Local is in use. Close other workspace sessions before writing.")
    })?;
    let data = open_local(&dir, init, password.as_deref().map(String::as_str))?;
    drop(password);
    let store = data.store().ok_or_else(|| Failure::operation("Cannot open Local."))?;
    let inventory = Inventory::new(store.clone());
    let hosts = || {
        inventory
            .hosts(HostSource::All, String::new())
            .map_err(|_| Failure::operation("Cannot read saved Hosts."))
    };
    let mut report = json!({"version": 1, "profile": "local"});
    let message = match options.action {
        Action::Init => "Local is ready. Add a Login with sssh host add.".to_owned(),
        Action::Add { name, address, port, username, source } => {
            let label = name.as_ref().unwrap_or(&address);
            if hosts()?.iter().any(|h| h.name.eq_ignore_ascii_case(label)) {
                return Err(Failure::operation("Host name already in use. Check sssh host list."));
            }
            let details = inventory
                .add_host(NewHost { name, address, port, username, sign_in: sign_in(source)? })
                .map_err(Failure::operation)?;
            let login = &details.logins[0].id;
            report["hostId"] = json!(details.summary.id);
            report["loginId"] = json!(login);
            format!(
                "Saved Login {login}. Verify it with sssh host trust {login} --fingerprint SHA256:<expected>."
            )
        }
        Action::Trust { target, fingerprint } => {
            let hosts = hosts()?;
            let row = cli::select(&hosts, &target, None).map_err(Failure::operation)?;
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?
                .block_on(cli::trust_first_host_key(&store, row, &fingerprint))
                .map_err(Failure::operation)?;
            report["hostId"] = json!(row.host.id);
            report["loginId"] = json!(row.login.id);
            report["fingerprint"] = json!(fingerprint);
            format!("Verified host key for Login {}.", row.login.id)
        }
    };
    let mut out = io::stdout().lock();
    if options.json {
        writeln!(out, "{report}")?;
    } else {
        writeln!(out, "{message}")?;
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(words: &[&str], default: Option<OsString>) -> Result<Options, Failure> {
        parse(words.iter().map(OsString::from).collect(), default)
    }

    #[test]
    fn setup_requires_explicit_local_scope_when_personal_is_selected() {
        let personal = uuid::Uuid::now_v7().to_string();
        assert!(args(&["init"], Some(personal.clone().into())).is_err());
        assert!(args(&["init", "--profile", &personal], None).is_err());
        assert!(args(&["init", "--profile", "local"], Some(personal.into())).is_ok());
        assert!(args(&["host", "trust", "build"], None).is_err());
        assert!(args(&["init", "--password-stdin"], None).is_err());
    }

    #[test]
    fn host_add_accepts_exactly_one_non_argument_secret() {
        let add = ["host", "add", "--address", "example.test", "--user", "qa"];
        let run = |extra: &[&str]| args(&[&add[..], extra].concat(), None);
        assert!(run(&["--password-stdin"]).is_ok());
        assert!(run(&["--identity-file", "private key", "--port", "2222"]).is_ok());
        for extra in [
            &[][..],
            &["--password", "value"],
            &["--password-stdin", "--identity-file", "file"],
            &["--port", "0", "--password-stdin"],
            &["--password-stdin", "--user", "other"],
            &["--password-stdin", "--name", "--port"],
            &["--identity-file", "--password-stdin"],
        ] {
            assert_eq!(run(extra).err().unwrap().code, 2);
        }
    }

    #[test]
    fn credentials_are_bounded_utf8_with_significant_whitespace() {
        assert_eq!(read_secret(" x \r\n".as_bytes()).unwrap().as_str(), " x \r\n");
        assert!(read_secret(io::empty()).is_err());
        assert!(read_secret(&[0xff][..]).is_err());
        assert!(read_secret(vec![b'x'; MAX_SSH_INPUT].as_slice()).is_ok());
        assert!(read_secret(vec![b'x'; MAX_SSH_INPUT + 1].as_slice()).is_err());
    }
}
