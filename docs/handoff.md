# Current handoff

## Most recent implementation

- Parent: [#5 Sign in and manage the user profile](https://github.com/mijelsma/matrix-workspace-client/issues/5)
- Issue: [#51 Sign in to a Matrix homeserver with a password](https://github.com/mijelsma/matrix-workspace-client/issues/51)
- Next: [#52 Restore a signed-in Matrix session after restart](https://github.com/mijelsma/matrix-workspace-client/issues/52)
- Integration: temporary pre-0.1.0 direct-to-`main` workflow; no pull request.

The focused slice builds on homeserver and login-method discovery. GPUI presents
username and masked password controls only when the server advertises password
authentication. An application-owned port submits a non-debuggable credential
request to the Matrix adapter, which performs the SDK login and retains the live
authenticated client. Presentation receives only the Matrix user ID. Credentials
are never included in errors or accessible test output, and the password field is
cleared immediately after submission. Session persistence, restart restoration,
logout, SSO, sync, and profiles remain separate work.

## Verification state

- 32 focused core, Matrix, and GPUI tests pass. They cover request validation,
  mock-homeserver SDK success and forbidden responses, retained client ownership,
  masked-input privacy, desktop/narrow rendering, safe error states, local empty
  input rejection, and cancellation when the owning server changes.
- The running macOS GPUI component gallery was inspected at its desktop size and
  at 620 × 780. The login controls remain compact on desktop and stack without
  clipping on narrow screens. The running 620 × 780 workspace shell retained its
  header, server controls, bounded timeline, and composer without horizontal
  overflow.
- Formatting, affected-crate Clippy with warnings denied, the dependency-direction
  test, native focused tests, and stable `wasm32-unknown-unknown` shell compilation
  passed. The stable WASM target was installed after the first check reported it
  missing. A debug-linker compact-unwind size warning remains a toolchain/linker
  warning, not a Rust or application warning.
- No real account was used, so real-homeserver password authentication remains
  unverified. Automatic CI and the complete release gate remain paused by owner
  direction.

Review is self-review unless a separate reviewer is explicitly recorded. Continue
with #52 so the in-memory authenticated client becomes a securely restorable
session instead of growing a parallel client-construction path.
