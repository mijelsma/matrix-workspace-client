# Engineering rules

These rules apply to humans and coding agents. Treat them as review requirements, not suggestions.

## Work from a ticket

- Every non-trivial change starts with a focused issue containing context, scope, acceptance criteria, and explicit non-goals.
- Use a branch named `issue/<number>-<short-kebab-description>`.
- Keep pull requests small enough to review. An issue may contain multiple coherent commits; it does not need to be forced into one commit.
- Pull requests must link the issue, explain the design, list verification performed, and identify deferred work.
- Do not auto-merge. A human chooses when design and product decisions are accepted.

## Architecture

- Keep Matrix SDK code out of the GPUI crate. The UI renders application-owned snapshots and emits commands.
- Keep GPUI types out of the domain and Matrix crates.
- The Matrix adapter owns login, SDK client lifecycle, sync, encryption state, and SDK persistence.
- Prefer established GPUI Kit components and matrix-rust-sdk facilities over local frameworks or wrappers.
- Add an abstraction only when it protects a real boundary or has more than one credible implementation. Do not create interfaces speculatively.
- Prefer one primary type or component per file when practical. Name files after that responsibility.
- Organize by cohesive capability. Avoid generic `utils`, `helpers`, or `manager` dumping grounds.
- Keep functions and modules focused. Split files when separate responsibilities emerge; do not split code merely to satisfy a line count.

## Maintenance

- Do not leave dead code, commented-out implementations, unused dependencies, duplicate helpers, or placeholder paths.
- Apply the boy-scout rule within the touched area: leave it a little clearer without hiding unrelated rewrites in the change.
- Do not weaken types to make integration easier. Translate Matrix SDK types at the adapter boundary.
- Never log access tokens, recovery keys, secrets, or decrypted message content.
- Never claim encryption, authentication, synchronization, persistence, or calling works without an automated test or a documented manual verification against a real homeserver.

## Verification

- Domain behavior requires deterministic unit tests.
- UI behavior should use GPUI Kit's headless test support where it adds meaningful confidence.
- Matrix behavior should use the smallest suitable layer: unit tests for mapping, integration tests for persistence, and an opt-in real-homeserver suite for protocol behavior.
- Before requesting review, run formatting, Clippy with warnings denied, and all workspace tests.
- A dependency upgrade must explain why it is needed and verify the GPUI Kit/GPUI pairing still builds.

