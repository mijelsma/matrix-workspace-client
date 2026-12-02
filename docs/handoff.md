# Current handoff

## Most recent implementation

- Parent: [#2 Validate the GPUI desktop/web and Matrix foundation](https://github.com/mijelsma/matrix-workspace-client/issues/2)
- Epic: [#4 Run the client on desktop and web](https://github.com/mijelsma/matrix-workspace-client/issues/4)
- Issue: [#60 Select messages and write multiline Unicode text](https://github.com/mijelsma/matrix-workspace-client/issues/60)
- Next: [#61 Render CJK text correctly in the browser](https://github.com/mijelsma/matrix-workspace-client/issues/61)
- Integration: temporary pre-0.1.0 direct-to-`main` workflow; no pull request.

The focused slice keeps GPUI Kit's existing selectable `TextView` and multiline
`Textarea` as the sole owners. Workspace integration coverage now drags across a
real rendered message, copies the exact selection, enters emoji and Japanese text
on two lines with Shift+Enter, and commits a platform text composition. The only
production change exposes the existing message-content bounds to the test harness;
it does not add another selection or input implementation.

## Verification state

- All 19 app tests pass. The new interaction uses real pointer, clipboard,
  keyboard, Unicode, and text-composition paths in the workspace screen.
- Affected-crate Clippy passes with warnings denied. `cargo xtask fast` passes
  formatting, workspace/all-target compilation, dependency boundaries, and project
  skill checks. Automatic CI and the complete release gate remain paused.
- The Trunk-served WASM application was exercised in an isolated Chrome profile.
  Drag selection was visibly rendered, and browser Shift+Enter plus IME events
  produced the exact platform-textarea value `Hello 🌍\nこんにちは日本語`.
  Browser shortcut-to-system-clipboard behavior is not claimed from that run.
  Japanese glyphs rendered as replacement boxes in the canvas despite correct
  stored input; the separate P0 bug is #61. The temporary profile and screenshots
  were removed.

Review is self-review unless a separate reviewer is explicitly recorded. Do not
declare #2 complete until each remaining platform and interaction criterion has
actual evidence rather than compilation inference.
