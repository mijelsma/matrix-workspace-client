# Current handoff

## Most recent implementation

- Parent: [#5 Sign in and manage the user profile](https://github.com/mijelsma/matrix-workspace-client/issues/5)
- Epic: [#55 Sign out without silently deleting local Matrix data](https://github.com/mijelsma/matrix-workspace-client/issues/55)
- Issue: [#56 Sign out while keeping local Matrix data](https://github.com/mijelsma/matrix-workspace-client/issues/56)
- Next: [#57 Remove local Matrix data on desktop](https://github.com/mijelsma/matrix-workspace-client/issues/57)
- Integration: temporary pre-0.1.0 direct-to-`main` workflow; no pull request.

The focused slice adds ordinary sign-out to the existing account-session owner.
It attempts remote Matrix logout, removes the native/browser session credential
record, drops the active client, and deliberately leaves the encrypted SDK/crypto
store intact. Revoked or offline remote sessions become an explicit
`NotConfirmed` local-sign-out outcome instead of a false success. Destructive
desktop and browser data removal remain separate #57/#58 actions with confirmation.

## Verification state

- 47 focused core, Matrix, and GPUI tests pass. They cover remote-confirmed
  and revoked-session local logout, credential removal with retained SDK data,
  repeated sign-out rejection, deterministic browser record save/reuse/replacement,
  missing/corrupt/unavailable and cross-account rejection, native SDK-store
  reopen/restore, startup UI states,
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
- The updated component gallery was run on macOS and the authenticated account
  state plus ordinary `Sign out` control were visually inspected. The action is
  clearly separate from destructive data removal and fits the shared account panel.

Review is self-review unless a separate reviewer is explicitly recorded. Continue
with #55 through the same account-session owner; do not make corrupt-record
recovery silently delete SDK/crypto data.
