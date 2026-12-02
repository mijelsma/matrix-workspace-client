# Matrix Workspace Client

A fast, native, desktop-first Matrix client with a familiar workspace interface. The application is written in Rust with GPUI, GPUI Kit, and matrix-rust-sdk. It does not use a browser engine, React, Tauri, Electron, or a webview.

## Current status

This repository is at its first bootstrap milestone. It currently provides:

- a runnable native GPUI application;
- a Slack-style workspace and conversation shell;
- a virtualized demonstration timeline;
- a UI-independent Rust domain model with tests.

It does **not** yet connect to Matrix. Login, synchronization, local persistence, encryption, message sending, and calls are not implemented or verified. Follow the [roadmap](docs/roadmap.md) for the planned delivery order.

## Technology

- Rust 1.100.1 (pinned)
- [GPUI Kit 0.12.0](https://github.com/longbridge/gpui-kit), which supplies its compatible GPUI version
- [matrix-rust-sdk 0.20.0](https://github.com/matrix-org/matrix-rust-sdk) for the future Matrix adapter

## Run locally

Install Rust with `rustup`, then run:

```sh
cargo run -p matrix-workspace-client
```

Quality checks:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

See [CONTRIBUTING.md](CONTRIBUTING.md) before making a change and [docs/architecture.md](docs/architecture.md) for the dependency boundaries.

## License

Matrix Workspace Client is free software licensed under the GNU Affero General Public License v3.0 only (`AGPL-3.0-only`).

