---
name: matrix-verify
description: Select, run, and report trustworthy verification for Matrix Workspace Client. Use for tests, bug reproduction, CI design, native or WASM compilation, application runtime checks, Matrix interoperability, persistence, accessibility, or platform evidence.
---

# Testing and runtime verification

Verification reports what was actually exercised. Keep planned, implemented,
compiled, tested, runtime-verified, merged, and released status distinct.

## Choose evidence by risk

- Domain invariants: deterministic unit and property tests where useful.
- Application use cases: tests through abstract ports, including error and
  cancellation behavior.
- Infrastructure: adapter and persistence integration tests, migration tests, and
  opt-in real-service tests where credentials/environment are available.
- GPUI behavior: supported headless tests plus manual runtime interaction for
  rendering, focus, selection, input, IME, accessibility, and responsiveness.
- Bugs: reproduce first, add a failing regression test where practical, then show
  the same path succeeds after the fix.

Mocks prove behavior at an external boundary; they do not prove a real Matrix
homeserver, encryption store, identity provider, browser, or operating system.

## Standard gate

Use the fast gate for compact implementation feedback:

```sh
cargo xtask fast
```

It checks formatting, native workspace compilation, project skill/router
consistency, and Cargo dependency boundaries. During the current pre-0.1.0 phase,
prefer narrower affected checks and do not run the complete gate for every push.
Run the complete pinned-toolchain gate when the owner requests it and before
declaring 0.1.0 ready:

```sh
cargo xtask ci
```

The command runs formatting, Clippy with warnings denied, all workspace tests,
project skill/router validation, stable `wasm32-unknown-unknown` compilation for
the web-capable library, and Cargo dependency-boundary checks. Install the target
with `rustup target add wasm32-unknown-unknown` when the command reports it
missing. It is the release-quality gate, not an ordinary development-loop step
while automatic CI is paused.

GitHub CI is manual while the owner has paused automatic checks during pre-0.1.0
development. A requested manual run executes the complete macOS gate plus Linux
and Windows compilation. Run narrower affected checks during development.
Never change assertions to match a bug, disable a meaningful check, suppress a
failure, or fabricate a result. Rerun affected checks after each repair.

## Platform coverage

- macOS CI runs the fast gate for drafts and the full gate once a pull request is
  ready; both can compile native application code.
- Linux and Windows CI compile the workspace; this is not runtime verification.
- WASM compilation proves type/link compatibility for the checked target only. It
  does not prove browser startup, DOM/canvas integration, input, storage, worker,
  notification, or background-delivery behavior.
- Hardware, desktop portals, keychains, notifications, media devices, signing,
  installers, and update flows require target-specific runtime evidence.

Record command, target, toolchain, outcome, and any unverified behavior in the PR.

## Runtime exercise

When relevant, run the application and exercise realistic data and the exact user
path. Check large and variable-height timelines, last-read/scroll restoration,
text selection/copy, multiline Unicode/emoji/IME input, keyboard/focus,
responsive layout, loading/empty/error/reconnecting/permission states, and async
cleanup. Screenshots may support visible results but do not replace interaction.

For Matrix work, use a test environment when available and record whether it
covered two-account messaging, existing encrypted Element history, device
verification/recovery, restart persistence, reconnection, duplicate-send
prevention, native/web differences, and unavailable-key recovery. Never expose
secrets or real decrypted content in evidence.

For visible changes, apply `$matrix-ui`: run both a representative desktop width
and a narrow width, inspect the actual rendered app, compare it with the design
direction, and capture safe synthetic-data screenshots when possible. Report which
states and interactions were not exercised. Never label compilation or a headless
frame render as visual verification.

## Report evidence

State each command/check and exact result, manual scenario and observed result,
platform/target, environment limitations, and remaining unverified acceptance
criteria. A failed or blocked criterion remains visible; it is not silently
treated as passed.
