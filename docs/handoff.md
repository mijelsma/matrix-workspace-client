# Current handoff

## Most recent implementation

- Parent: [#2 Validate the GPUI desktop/web and Matrix foundation](https://github.com/mijelsma/matrix-workspace-client/issues/2)
- Epic: [#4 Run the client on desktop and web](https://github.com/mijelsma/matrix-workspace-client/issues/4)
- Issue: [#62 Keep large timelines bounded while scrolling](https://github.com/mijelsma/matrix-workspace-client/issues/62)
- Next: continue the next unblocked acceptance slice from [#2](https://github.com/mijelsma/matrix-workspace-client/issues/2).
- Integration: temporary pre-0.1.0 direct-to-`main` workflow; no pull request.

The existing GPUI Kit variable-height virtual list remains the sole timeline
owner. A real workspace interaction test feeds it 1,000 synthetic messages with
three different content lengths, verifies that fewer than 20 visible rows are
mounted, scrolls 25,000 pixels into the history, verifies that initial rows are
released and deep rows appear, and proves an ordinary rerender retains that visible
range. Test data remains isolated from production integrations.

## Verification state

- All 20 app tests pass, including the large-timeline test and the existing desktop
  and narrow-layout coverage. Affected-crate Clippy passes with warnings denied,
  stable-Rust WASM compilation passes, and `cargo xtask fast` passes. Automatic CI
  and the complete release gate remain paused.
- The large-history evidence uses the real GPUI scroll event and rendered message
  component, so no additional visual claim is inferred from compilation. Matrix
  pagination, unread anchors, cross-room restoration, and persisted read positions
  remain outside this focused slice.

Review is self-review unless a separate reviewer is explicitly recorded. Do not
declare #2 complete until each remaining platform and interaction criterion has
actual evidence rather than compilation inference.
