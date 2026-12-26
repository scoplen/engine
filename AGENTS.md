# Scoplen Engine contributor guidance

This file applies throughout the repository. Read [project principles](PROJECT_PRINCIPLES.md),
[contributing](CONTRIBUTING.md), [Craft](.agents/skills/plystra-craft/SKILL.md)
and [Craft for code](.agents/skills/plystra-craft-code/SKILL.md).

Keep platform-specific code in `scoplen-client-platform`, domain behavior in
`scoplen-client-core` and command adapters in `scoplen-engine`. Protocol contracts
belong to [Proto](https://github.com/scoplen/proto). Keep installers, signing
keys and application updates outside the engine.

Run the [Cargo checks](README.md#building-and-checking) and targeted tests for
the affected behavior. Exercise trust and permission failures with disposable
fixtures. Never use a live profile for tests or print keys and passwords.
Update public usage guidance when behavior changes. Keep release and publishing
operations separate from code changes.
