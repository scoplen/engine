// SPDX-License-Identifier: Apache-2.0
//! First connection through the standalone executable and a disposable loopback SSH peer.

use crate::connection::test_peer::Peer;
use std::{
    fs::File,
    path::{Path, PathBuf},
    process::Stdio,
    sync::atomic::Ordering,
    time::Duration,
};
use tokio::{io::AsyncWriteExt, process::Command, time::timeout};

const PASSWORD: &str = "disposable-trust-password";

struct Cli<'a> {
    binary: &'a Path,
    directory: &'a Path,
}

impl Cli<'_> {
    async fn run(&self, args: &[&str], expected: i32) -> Vec<u8> {
        let password = args.contains(&"--password-stdin");
        let output = timeout(Duration::from_secs(60), async {
            let mut child = Command::new(self.binary)
                .args(args)
                .env("SPL_DATA_DIR", self.directory)
                .env_remove("SPL_CLI_PROFILE")
                .stdin(if password { Stdio::piped() } else { Stdio::null() })
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .expect("start the standalone sssh executable");
            if password {
                let mut input = child.stdin.take().unwrap();
                input.write_all(PASSWORD.as_bytes()).await.unwrap();
            }
            child.wait_with_output().await
        })
        .await
        .expect("sssh timed out")
        .expect("wait for sssh");
        for stream in [&output.stdout, &output.stderr] {
            assert!(
                !String::from_utf8_lossy(stream).contains(PASSWORD),
                "sssh disclosed a password"
            );
        }
        assert_eq!(output.status.code(), Some(expected), "unexpected exit for {args:?}");
        output.stdout
    }
}

#[cfg(windows)]
impl Drop for Cli<'_> {
    fn drop(&mut self) {
        scoplen_client_platform::keystore::local_key_store(self.directory)
            .unwrap()
            .delete()
            .expect("remove the temporary workspace's native key");
    }
}

#[tokio::test]
#[ignore = "requires a built standalone sssh executable and a native test keystore"]
async fn standalone_first_connection() {
    let binary = PathBuf::from(
        std::env::var_os("SCOPLEN_CONFIG_GENERATE_HELPER").expect("provide the built sssh path"),
    );
    assert!(binary.is_absolute() && binary.is_file());
    let directory = tempfile::tempdir().unwrap();
    let cli = Cli { binary: &binary, directory: directory.path() };
    #[cfg(target_os = "macos")]
    let _keychain = {
        // The helper can reopen a test Keychain slot, but would create a new one in
        // the default Keychain. Provision only the slot and leave database creation to init.
        assert_eq!(std::env::var("SCOPLEN_MACOS_TEST_KEYCHAIN").as_deref(), Ok("isolated"));
        let fixture = scoplen_client_platform::keystore::LoginKeychainTestFixture::new(
            cli.directory,
            cli.binary,
        )
        .unwrap();
        crate::local_key::LocalKeys::new(cli.directory, Some(fixture.slot(cli.directory)))
            .begin()
            .unwrap();
        fixture
    };
    let database = cli.directory.join(crate::local_key::STORE_FILE);
    assert!(!database.exists());
    cli.run(&["init"], 0).await;
    assert!(database.is_file());

    let peer = Peer::start().await;
    cli.run(
        &[
            "host",
            "add",
            "--name",
            "build",
            "--address",
            "127.0.0.1",
            "--user",
            "trust-fixture",
            "--port",
            &peer.port.to_string(),
            "--password-stdin",
        ],
        0,
    )
    .await;
    let listing = cli.run(&["host", "list", "--json"], 0).await;
    cli.run(&["init"], 0).await;
    assert_eq!(cli.run(&["host", "list", "--json"], 0).await, listing);
    let report: serde_json::Value = serde_json::from_slice(&listing).unwrap();
    assert!(report["version"] == 1 && report["profile"] == "local");
    let logins = report["logins"].as_array().unwrap();
    assert_eq!(logins.len(), 1);
    let login = &logins[0];
    assert!(login["host"] == "build" && login["username"] == "trust-fixture");
    assert!(login["address"] == "127.0.0.1" && login["port"] == peer.port);

    let execute = ["build", "printf", "scoplen-interactive-ok"];
    let trust = ["host", "trust", "build", "--fingerprint", peer.key.fingerprint.as_str()];
    cli.run(&execute, 255).await;
    let other_key = Peer::start().await.key.fingerprint.clone();
    cli.run(&["host", "trust", "build", "--fingerprint", &other_key], 1).await;
    cli.run(&execute, 255).await;

    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(cli.directory.join(".workspace.lock"))
        .unwrap();
    lock.try_lock().unwrap();
    cli.run(&trust, 1).await;
    drop(lock);
    cli.run(&execute, 255).await;
    cli.run(&trust, 0).await;
    cli.run(&trust, 0).await;
    assert_eq!(peer.authentications.load(Ordering::SeqCst), 0);
    assert_eq!(peer.session_channels.load(Ordering::SeqCst), 0);

    assert!(cli.run(&execute, 0).await == b"scoplen-interactive-ok");
    cli.run(&["build", "exit", "7"], 7).await;
    assert_eq!(peer.authentications.load(Ordering::SeqCst), 2);
    assert_eq!(peer.session_channels.load(Ordering::SeqCst), 2);
}
