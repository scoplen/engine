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
