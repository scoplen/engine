// SPDX-License-Identifier: Apache-2.0
//! Verify the downstream registry without linking a desktop package.

use std::{collections::BTreeSet, convert::Infallible, path::Path};

use tauri_specta::{BuilderConfiguration, LanguageExt};

mod host {
    /// Report a host-specific package label.
    #[tauri::command]
    #[specta::specta]
    pub fn package_label() -> &'static str {
        "test host"
    }
}

#[derive(Default)]
struct Names(BTreeSet<String>);

impl LanguageExt for &mut Names {
    type Error = Infallible;

    fn export(self, config: &BuilderConfiguration, _: &Path) -> Result<(), Infallible> {
        self.0.extend(config.commands.iter().map(|op| op.name().to_owned()));
        assert_eq!(self.0.len(), config.commands.len());
        Ok(())
    }
}

#[test]
fn an_external_host_adds_commands_without_replacing_or_leaking_shared_operations() {
    let mut host = Names::default();
    let mut shared = Names::default();
    scoplen_engine::workspace_ipc!(host::package_label).export(&mut host, "").unwrap();
    scoplen_engine::ipc().export(&mut shared, "").unwrap();
    assert!(host.0.remove("package_label"));
    assert!(shared.0.contains("session_connect"));
    assert!(shared.0.contains("inventory_hosts"));
    assert_eq!(host.0, shared.0);
}
