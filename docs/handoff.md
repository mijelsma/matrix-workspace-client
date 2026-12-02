# Current handoff

## Active implementation

- Parent: [#2 Validate the GPUI desktop/web and Matrix foundation](https://github.com/mijelsma/matrix-workspace-client/issues/2)
- Issue: [#49 Connect the workspace shell to homeserver discovery](https://github.com/mijelsma/matrix-workspace-client/issues/49)
- Integration: temporary pre-0.1.0 direct-to-`main` workflow; no pull request.

The focused slice connects the representative workspace screen to the existing
credential-free Matrix homeserver probe. The GPUI crate consumes an
application-owned discovery port; the Matrix crate implements it; the new shell
crate is the concrete desktop/web composition root. Login, session persistence,
sync, room loading, sending, and production encryption flows remain excluded.

## Verification state

- Core, Matrix, and GPUI unit/integration tests pass, including loading, success,
  safe error, desktop/narrow, and existing composer behavior.
- The dependency-rule tests pass with GPUI isolated from matrix-rust-sdk and the
  shell limited to composition.
- The native macOS app was run and visually inspected with the real adapter
  injected. Automated pointer input was blocked by macOS Accessibility policy and
  is not claimed.
- The stable-Rust `wasm32-unknown-unknown` shell target compiles; Trunk built and
  served the current entry and headless Chrome rendered the workspace at 1280 ×
  900. Native desktop and narrow windows were also inspected.
- A credential-free public probe resolved `matrix.org` to
  `https://matrix-client.matrix.org/` and reported Matrix versions v1.0–v1.17.
- Automatic CI and the complete release gate remain paused by owner direction.

Review is self-review unless a separate reviewer is explicitly recorded. After
#49 is verified and integrated, immediately select the next unblocked focused
0.1.0 issue.
