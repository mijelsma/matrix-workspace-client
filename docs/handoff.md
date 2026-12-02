# Current handoff

## Most recent implementation

- Parent: [#2 Validate the GPUI desktop/web and Matrix foundation](https://github.com/mijelsma/matrix-workspace-client/issues/2)
- Epic: [#4 Run the client on desktop and web](https://github.com/mijelsma/matrix-workspace-client/issues/4)
- Issue: [#63 Switch channels with the keyboard](https://github.com/mijelsma/matrix-workspace-client/issues/63)
- Next: continue the next unblocked acceptance slice from [#2](https://github.com/mijelsma/matrix-workspace-client/issues/2).
- Integration: temporary pre-0.1.0 direct-to-`main` workflow; no pull request.

Channel rows now reuse GPUI Kit's unstyled button primitive as their sole pointer,
focus, keyboard-activation, and accessibility owner while retaining the existing
Slack-inspired layout, unread badges, selected state, and hover treatment. Tab and
Shift+Tab follow display order; Enter and Space switch the selected room. Keyboard
focus uses the shared high-contrast color with a 2 px border.

## Verification state

- All 21 app tests pass. The new real workspace interaction traverses channel rows
  in both directions, activates one with Enter and another with Space, and verifies
  the conversation composer follows each selection. Affected-crate Clippy passes
  with warnings denied, stable-Rust WASM compilation passes without persistent
  build artefacts, and `cargo xtask fast` passes. Automatic CI and the complete
  release gate remain paused.
- A native macOS run confirmed that the desktop layout, selection, unread, and
  composer states remain intact after the control change. The interaction test
  observes actual focus and activation; no pixel-comparison claim is inferred from
  that test. Broader workspace keyboard traversal and a complete accessibility
  review remain open foundation evidence.

Review is self-review unless a separate reviewer is explicitly recorded. Do not
declare #2 complete until each remaining platform and interaction criterion has
actual evidence rather than compilation inference.
