# Current handoff

## Most recent implementation

- Parent: [#2 Validate the GPUI desktop/web and Matrix foundation](https://github.com/mijelsma/matrix-workspace-client/issues/2)
- Epic: [#4 Run the client on desktop and web](https://github.com/mijelsma/matrix-workspace-client/issues/4)
- Issue: [#61 Render CJK text correctly in the browser](https://github.com/mijelsma/matrix-workspace-client/issues/61)
- Next: continue the next unblocked acceptance slice from [#2](https://github.com/mijelsma/matrix-workspace-client/issues/2).
- Integration: temporary pre-0.1.0 direct-to-`main` workflow; no pull request.

The WASM shell now registers one shared Noto Sans CJK 2.004 OpenType Collection
with the existing browser fonts. It covers Japanese, Simplified Chinese,
Traditional Chinese, Hong Kong Chinese, and Korean without adding per-component
fallback logic. The 19,484,784-byte asset is WASM-only; its pinned source,
SHA-256, license, and measured 13,599,598-byte Brotli quality-5 payload are stored
beside it. Native builds continue to use platform fonts.

## Verification state

- All 19 app tests and the shell tests pass. Affected-crate Clippy passes with
  warnings denied, stable-Rust WASM compilation passes, and `cargo xtask fast`
  passes. Automatic CI and the complete release gate remain paused.
- The Trunk-served WASM application was exercised in an isolated clean Chrome
  profile. Timeline and composer visibly rendered `こんにちは`, `简体中文`,
  `繁體中文`, and `한국어` without replacement boxes. Shift+Enter plus a Korean
  composition event preserved the exact textarea value
  `Hello 🌍\nこんにちは 简体中文 繁體中文 한국어`. The temporary profile and
  screenshots were removed.

Review is self-review unless a separate reviewer is explicitly recorded. Do not
declare #2 complete until each remaining platform and interaction criterion has
actual evidence rather than compilation inference.
