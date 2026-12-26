# Scoplen Engine

Shared Rust libraries for the [Scoplen desktop app](https://github.com/scoplen/client)
and [sssh](https://github.com/scoplen/sssh). Install either application independently.
This repository builds libraries and tests. It does not install a desktop app or a CLI.

| Crate | Responsibility |
| --- | --- |
| `scoplen-client-core` | Local inventory, profiles, SSH sessions, transfers, tunnels, encrypted sync and team access |
| `scoplen-client-platform` | Operating-system key storage, SSH agents, clipboard and terminal integration |
| `scoplen-engine` | Command-line dispatch, typed native commands and workspace lifecycle |

## Running the CLI

`sssh` does not launch or download the desktop app. Direct connections, profile and
host listing, OpenSSH generation and command discovery run without opening a window.
Advanced `workspace run` and `workspace shell` operations use a private, hidden system
WebView with a small bundled preferences page. These commands require an interactive
desktop session and the platform WebView runtime. Desktop update operations are
registered only by the CLI shipped with the desktop application.

Both distributions share the local application identifier and profile format. The
workspace lock prevents two processes from owning the same profile catalog at once.
Use an isolated `SPL_DATA_DIR` for tests. Keep private keys, passphrases and live
profile data out of fixtures and logs.

## Building and checking

Use the pinned Rust toolchain and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)
for Windows or macOS. Cargo fetches the [protocol libraries](https://github.com/scoplen/proto)
at an exact revision. Building does not require sibling repositories, a frontend
build, Node.js or pnpm.

```sh
cargo build --locked --workspace
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-targets
```

The separate script tests use Node's built-in test runner. CI also checks real
OpenSSH interoperability, native agents and dependency policy. Review the
[checks](.github/workflows/check.yml) before changing a platform boundary.
Consumers pin the same engine revision for every crate they use and carry the
workspace's protocol patches in their root manifest. Rebuild and test each
distribution before advancing its pin.

Contributions use SPDX headers and Developer Certificate of Origin sign-offs
(`git commit -s`). [Apache License 2.0](LICENSE) · [Security](SECURITY.md)
