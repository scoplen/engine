# Scoplen Engine principles

Scoplen is a Plystra project maintained by the Scoplen team. These shared
libraries follow [Plystra Craft 3.1.0](https://github.com/plystra/craft).

- A local SSH connection must work without an account, a sync server or a desktop app.
- Verify the host before sending credentials. Require independent confirmation
  for initial trust and a separate review for a changed key.
- Apply the same permission, profile and credential checks to every entry point.
- Keep one owner for workspace writes. A read-only command must never initialize,
  migrate or replace a workspace.
- Keep secrets out of diagnostics. Preserve remote exit status and distinguish
  an interrupted operation from confirmed success.

Use the [build and test commands](README.md#building-and-checking) and verify
changes through the affected application before updating its dependency.
