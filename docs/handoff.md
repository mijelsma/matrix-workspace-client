# Current handoff

## Most recent implementation

- Parent: [#5 Sign in and manage the user profile](https://github.com/mijelsma/matrix-workspace-client/issues/5)
- Epic: [#52 Restore a signed-in Matrix session after restart](https://github.com/mijelsma/matrix-workspace-client/issues/52)
- Issue: [#53 Restore a native Matrix session from secure storage](https://github.com/mijelsma/matrix-workspace-client/issues/53)
- Next: [#54 Restore a browser Matrix session from persistent storage](https://github.com/mijelsma/matrix-workspace-client/issues/54)
- Integration: temporary pre-0.1.0 direct-to-`main` workflow; no pull request.

The focused slice replaces the password-only Matrix adapter with one account
session owner. Native password login now transfers the SDK session into an
encrypted, account-specific SQLite store before reporting success. The session
record, tokens, and random store passphrase live in the platform credential
service; blocking credential operations run off the GPUI thread. Startup restores
the same SDK store through an application-owned port and presents loading,
authenticated, and safe failure states without exposing Matrix SDK types or
secrets. Browser persistence, logout/data removal, SSO, sync, and profiles remain
separate work.

## Verification state

- 38 focused core, Matrix, and GPUI tests pass. They cover request validation,
  mock-homeserver login, persistent SDK-store reopen/restore, revoked and corrupt
  session handling, retained client ownership, startup UI states, desktop/narrow
  behavior, masked-input privacy, and request cancellation.
- An explicit ignored macOS integration test signed in against a synthetic
  homeserver, persisted the session through a unique real Keychain entry and
  encrypted SDK store, then restored that same user/store in a fresh test process.
  The isolated Keychain record and temporary data directory were removed.
- Formatting, affected-crate Clippy with warnings denied, the Cargo dependency-
  direction test, and stable `wasm32-unknown-unknown` shell compilation with
  warnings denied passed. Automatic CI and the complete release gate remain
  paused by owner direction.
- Local Windows/Linux cross-target compilation was attempted but could not start
  the target C build because `x86_64-w64-mingw32-gcc` and
  `x86_64-linux-gnu-gcc` are not installed on this macOS host. No CI workflow was
  invoked; native Windows/Linux compilation and credential-store runtime remain
  pending evidence.
- The updated macOS workspace was run and visually inspected at desktop and
  narrow sizes. With no saved account it completed restoration into the existing
  connection state without clipping, horizontal overflow, or a stale loading
  panel; authenticated and restore-failure panels have automated rendering tests.
- No real account was used, so real-homeserver login and a live-account restart
  remain unverified. The synthetic fresh-process test is local macOS persistence
  evidence, not live-service evidence.

Review is self-review unless a separate reviewer is explicitly recorded. Continue
with #54 by extending the same account-session boundary for browser persistence,
without introducing a second authentication owner.
