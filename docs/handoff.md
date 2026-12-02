# Current handoff

## Most recent implementation

- Parent: [#5 Sign in and manage the user profile](https://github.com/mijelsma/matrix-workspace-client/issues/5)
- Epic: [#55 Sign out without silently deleting local Matrix data](https://github.com/mijelsma/matrix-workspace-client/issues/55)
- Issue: [#57 Remove local Matrix data on desktop](https://github.com/mijelsma/matrix-workspace-client/issues/57)
- Next: [#58 Remove local Matrix data in the browser](https://github.com/mijelsma/matrix-workspace-client/issues/58)
- Integration: temporary pre-0.1.0 direct-to-`main` workflow; no pull request.

The focused slice adds confirmed desktop data removal to the existing
account-session owner. Before ordinary desktop sign-out removes credentials, a
non-secret validated account/store locator is retained. A signed-out user can then
open a separate warning, cancel without side effects, or confirm deletion of only
that exact encrypted SDK store on a blocking worker. Corrupt identities, symlinks,
and active sessions are rejected; missing data succeeds idempotently; partial
failure keeps the locator for retry. Browser IndexedDB removal remains #58.

## Verification state

- 55 focused core, Matrix, and GPUI tests pass; two explicit macOS process-restart
  helpers remain ignored by the normal run. New coverage proves confirmation and
  cancellation, active-session rejection, exact store isolation, corrupt locator
  rejection, missing-data idempotence, partial failure with retained locator, and
  retry, and rejection of a valid locator for a different active account. Existing
  sign-in, restoration, sign-out, browser-record, responsive UI, masked-input, and
  cancellation coverage remains green.
- An explicit ignored macOS integration test signed in against a synthetic
  homeserver, persisted the session through a unique real Keychain entry and
  encrypted SDK store, then restored that same user/store in a fresh test process.
  The isolated Keychain record and temporary data directory were removed.
- Formatting, affected-crate Clippy with warnings denied, stable
  `wasm32-unknown-unknown` shell compilation with warnings denied, and all four
  Cargo dependency-direction tests passed. Automatic CI and the complete release
  gate remain paused.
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
- The updated component gallery was run on macOS at 1040 px and 620 px widths.
  The signed-in, retained-data, and confirmation states were visually inspected:
  the narrow form stacks without horizontal clipping, destructive controls remain
  separate from sign-in/sign-out, and the warning exposes distinct Cancel and
  Remove data actions. Headless GPUI interaction also exercised the confirmation.

Review is self-review unless a separate reviewer is explicitly recorded. Continue
with #58 through the same account-session owner and validated-identity invariant;
do not make corrupt-record recovery silently delete SDK/crypto data.
