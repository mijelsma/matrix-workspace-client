# Current handoff

## Most recent implementation

- Parent: [#5 Sign in and manage the user profile](https://github.com/mijelsma/matrix-workspace-client/issues/5)
- Epic: [#52 Restore a signed-in Matrix session after restart](https://github.com/mijelsma/matrix-workspace-client/issues/52)
- Issue: [#54 Restore a Matrix session after browser reload](https://github.com/mijelsma/matrix-workspace-client/issues/54)
- Next: [#55 Sign out and choose whether to remove local Matrix data](https://github.com/mijelsma/matrix-workspace-client/issues/55)
- Integration: temporary pre-0.1.0 direct-to-`main` workflow; no pull request.

The focused slice extends the existing account-session owner instead of creating a
browser-specific authentication path. Browser login transfers the Matrix session
into an account-specific encrypted IndexedDB store before reporting success. A
minimal `localStorage` record reopens that same store after reload. Missing,
unavailable, corrupt, revoked, or cross-account records map to the existing safe
restore states without clearing SDK data. Browser origin storage is explicitly
documented as weaker than an OS keychain. Logout/data removal, SSO, sync, and
profiles remain separate work.

## Verification state

- 44 focused core, Matrix, and GPUI tests pass. They cover request validation,
  deterministic browser record save/reuse/replacement, missing/corrupt/unavailable and
  cross-account rejection, native SDK-store reopen/restore, startup UI states,
  desktop/narrow behavior, masked-input privacy, and request cancellation.
- An explicit ignored macOS integration test signed in against a synthetic
  homeserver, persisted the session through a unique real Keychain entry and
  encrypted SDK store, then restored that same user/store in a fresh test process.
  The isolated Keychain record and temporary data directory were removed.
- Formatting, affected-crate Clippy with warnings denied, stable
  `wasm32-unknown-unknown` shell compilation with warnings denied, and the Cargo
  dependency-direction test passed. Automatic CI and the complete release gate
  remain paused.
- Local Windows/Linux cross-target compilation was attempted but could not start
  the target C build because `x86_64-w64-mingw32-gcc` and
  `x86_64-linux-gnu-gcc` are not installed on this macOS host. No CI workflow was
  invoked; native Windows/Linux compilation and credential-store runtime remain
  pending evidence.
- No dedicated browser test account is available in this worktree, so Chrome
  sign-in/reload restoration of a live device remains pending and must not be
  inferred from WASM compilation or deterministic storage tests.
- The Trunk-served browser entry was run in a clean Chrome profile and visually
  inspected before and after a hard reload. With no saved account, both starts
  completed restoration into the existing homeserver-connect state without a
  stale loader or layout regression. The temporary server/profile were removed.

Review is self-review unless a separate reviewer is explicitly recorded. Continue
with #55 through the same account-session owner; do not make corrupt-record
recovery silently delete SDK/crypto data.
