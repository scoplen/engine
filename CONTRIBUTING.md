# Contributing to Scoplen Engine

Read the [project principles](PROJECT_PRINCIPLES.md) and run the
[repository checks](README.md#building-and-checking). Include the affected
platform, reproduction steps and expected result when reporting a bug.
Report suspected vulnerabilities [privately](SECURITY.md).

Use an SPDX header on source files, a `type(scope): description` commit subject
and a Developer Certificate of Origin sign-off (`git commit -s`) on each commit.
The source uses the [Apache License 2.0](LICENSE). Distributed Craft references
carry their own license and source attribution.

Keep the engine independent of application source trees. Each consumer pins
one engine revision for every crate it uses and mirrors the protocol patches
from the root Cargo manifest. Test both applications against the same revision
when changing shared behavior. Check the generated desktop bindings and run the
standalone CLI with an isolated workspace, including refusal and retry paths.

Standalone CLI builds use the default `standalone` feature to embed the private
workspace page. Tauri hosts set `default-features = false` on `scoplen-engine`
and supply their own context through `run_desktop` and `run_desktop_cli`. This
keeps a single set of Windows version resources in each executable. Each
executable still links its Common Controls v6 manifest.
