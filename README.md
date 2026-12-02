# Matrix Workspace Client

A fast, native, desktop-first Matrix client with a familiar workspace interface. The application is written in Rust with GPUI, GPUI Kit, and matrix-rust-sdk. It does not use a browser engine, React, Tauri, Electron, or a webview.

## Current status

This repository is at its first bootstrap milestone. It currently provides:

- runnable native and browser GPUI applications;
- a Slack-style workspace and conversation shell;
- shared UI tokens/components, responsive desktop/narrow layouts, and a real
  multiline GPUI Kit composer;
- a virtualized synthetic-data timeline and lightweight component gallery;
- a UI-independent Rust domain model with tests;
- credential-free homeserver and supported sign-in-method discovery from the
  workspace shell, backed by matrix-rust-sdk;
- password authentication through an application-owned boundary; and
- encrypted persistent Matrix SDK stores, including native OS-credential storage
  and same-origin browser session restoration backed by IndexedDB.

Synchronization, message sending, SSO, and production encryption/recovery are not
implemented yet. Ordinary sign-out keeps the encrypted SDK store. On desktop and
in the browser, a separate explicitly confirmed action removes only the validated
last signed-out account store. Browser persistence is less isolated than an OS
keychain; its security and clearing behavior are documented in
[docs/architecture.md](docs/architecture.md). GitHub
[Milestones](https://github.com/mijelsma/matrix-workspace-client/milestones) and
linked Issues are the planning source of truth; [docs/roadmap.md](docs/roadmap.md)
is a navigation index.

## Technology

- Rust 1.100.1 (pinned)
- [GPUI Kit 0.12.0](https://github.com/longbridge/gpui-kit), which supplies its compatible GPUI version
- [matrix-rust-sdk 0.20.0](https://github.com/matrix-org/matrix-rust-sdk) for Matrix infrastructure

## Run locally

Install Rust with `rustup`, then run:

```sh
cargo run -p matrix-workspace-shell
```

The bundled content is synthetic and isolated from production integrations. Use
the focused development views with:

```sh
cargo run -p matrix-workspace-shell -- --narrow
cargo run -p matrix-workspace-shell -- --gallery
cargo run -p matrix-workspace-shell -- --gallery --narrow
```

Probe Matrix homeserver discovery without credentials:

```sh
cargo run -p matrix-workspace-matrix --example probe_homeserver -- matrix.org
```

Run the same workspace shell in a browser with
[Trunk](https://trunkrs.dev/):

```sh
cargo install trunk --locked
trunk serve --open
```

The browser entry uses the shared Rust/GPUI screen and synthetic preview data; it
does not add a separate JavaScript frontend.

The current UI direction and feedback questions are in
[docs/design/ui-direction.md](docs/design/ui-direction.md).

Use the fast local gate during development. The complete gate is reserved for
the 0.1.0 release-readiness check or an explicit owner request while automatic
CI is paused:

```sh
cargo xtask fast
cargo xtask ci
```

The fast command checks formatting, native workspace compilation, the skill/router structure, and Cargo dependency boundaries. The full command additionally verifies Clippy, workspace tests, and stable-Rust WASM compilation before a pull request is marked ready. Neither replaces target-specific runtime checks. See [CONTRIBUTING.md](CONTRIBUTING.md), [AGENTS.md](AGENTS.md), and [docs/architecture.md](docs/architecture.md) before making a change.

## License

Matrix Workspace Client is free software licensed under the GNU Affero General Public License v3.0 only (`AGPL-3.0-only`).

The browser bundle includes Noto Sans CJK under the SIL Open Font License 1.1.
Its license and pinned source details are in
[`crates/shell/assets/fonts`](crates/shell/assets/fonts).
