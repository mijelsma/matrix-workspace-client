# Current handoff

## Active implementation

- Parent: [#2 Validate the GPUI desktop/web and Matrix foundation](https://github.com/mijelsma/matrix-workspace-client/issues/2)
- Issue: [#43 Probe a Matrix homeserver through the SDK](https://github.com/mijelsma/matrix-workspace-client/issues/43)
- Branch: `feat/43-matrix-homeserver-probe`
- Pull request: [#44](https://github.com/mijelsma/matrix-workspace-client/pull/44), ready after the complete local gate passed.

The change adds a dedicated Matrix SDK infrastructure crate. Its credential-free
probe accepts a server name or secure homeserver URL, follows Matrix client
discovery, validates supported protocol versions, and returns SDK-independent
values. Login, persistence, encryption, sync, room data, and UI integration are
explicitly outside this slice.

## Evidence on the implementation diff

- Four deterministic adapter tests passed for a direct homeserver, delegated
  discovery, invalid or secret-bearing input, and unreachable-server errors.
- `cargo xtask fast` passed formatting, native workspace compilation,
  architecture checks, and skill/router checks on macOS.
- `cargo xtask wasm` compiled every workspace library for
  `wasm32-unknown-unknown`. Browser startup and interaction remain unverified.
- The runnable credential-free probe resolved `matrix.org` to
  `https://matrix-client.matrix.org/` and reported Matrix versions v1.0 through
  v1.17 on macOS.
- `cargo xtask ci` passed formatting, Clippy with warnings denied, 18 tests,
  architecture and skill/router checks, and stable WASM workspace-library
  compilation. Ready-state CI remains pending on the final documented diff.
  Review so far is self-review; no independent review is claimed.

No credentials, sessions, or real messages are accepted, persisted, logged, or
included in fixtures. The original SDK/URL-bearing error is not retained across
the infrastructure boundary.

## Workflow state and next action

Workflow PR [#42](https://github.com/mijelsma/matrix-workspace-client/pull/42)
is merged. Its ready-state macOS, Ubuntu, and Windows checks passed, and `main`
now requires agents to continue independent work up to a two-PR limit without
crossing the human-only merge boundary.

Mark PR #44 ready and follow all ready-state checks and review findings. A human
decides the merge. After handoff, select the next independent unblocked issue
only while the two-PR limit has capacity.
