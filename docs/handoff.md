# Current handoff

## Active implementation

- Parent: [#5 Sign in and manage the user profile](https://github.com/mijelsma/matrix-workspace-client/issues/5)
- Issue: [#50 Show available sign-in methods for a homeserver](https://github.com/mijelsma/matrix-workspace-client/issues/50)
- Integration: temporary pre-0.1.0 direct-to-`main` workflow; no pull request.

The focused slice extends credential-free homeserver discovery with Matrix login
capabilities. The Matrix adapter translates password, generic SSO, and safe
identity-provider names into application-owned types. The existing workspace
panel shows supported methods, custom-only guidance, and a distinct retry state
when login-method discovery fails. It does not submit credentials or start SSO.

## Verification state

- 24 focused core, Matrix, and GPUI tests pass, covering password + provider SSO,
  custom-only flows, login-method request failure, safe provider names, desktop
  and narrow presentation, and request cancellation.
- The real adapter resolved `matrix.org` to `https://matrix-client.matrix.org/`,
  reported Matrix v1.0–v1.17, and advertised password plus generic browser SSO.
- Headless Chrome entered `matrix.org` in the actual served GPUI application and
  rendered the real result at 1280 × 900. Resizing the same running page to 620 ×
  780 switched to the narrow layout without reload or horizontal document
  overflow (`innerWidth == scrollWidth == 620`).
- Visual inspection found and fixed status text overlapping the server input; the
  final desktop status wraps inside its owned column.
- Focused formatting, Clippy with warnings denied, dependency tests, native
  tests, and stable-Rust WASM compilation passed. Automatic CI and the complete
  release gate remain paused by owner direction.

Review is self-review unless a separate reviewer is explicitly recorded. After
#50 is integrated, continue with the next focused child of #5 rather than
implementing the epic as one broad change.
