# Architecture

## Goals

The application is a native Matrix client that behaves like a responsive workspace tool. Startup should show locally cached rooms and recent messages before a network sync completes. Timeline updates must be incremental and rendering must remain bounded as histories grow.

The central design rule is that GPUI renders application state; it does not own Matrix protocol state.

## Dependency direction

```text
matrix-workspace-client (GPUI application)
                 |
                 v
matrix-workspace-core (domain snapshots and commands)
                 ^
                 |
future matrix adapter (matrix-rust-sdk, persistence, sync, encryption)
```

The UI and Matrix adapter may both depend on the core. The core depends on neither. The UI must not call `matrix-sdk` directly, and the adapter must not expose SDK-specific event or room types to the UI.

## Current crates

### `crates/core`

Plain Rust domain types used to represent workspace snapshots. It has no GUI, networking, storage, or Matrix dependency. Its behavior is deterministic and unit tested.

### `crates/app`

The GPUI executable and presentation code. GPUI Kit is the only direct GPUI-family dependency so the compatible engine versions remain pinned together. The initial screen uses GPUI Kit's virtual list primitive for bounded timeline rendering.

The bundled workspace is explicitly demonstration data. It is not a fake Matrix implementation.

## Planned Matrix adapter

A later issue will add a separate crate around `matrix-sdk = 0.20.0`. That crate will own:

- homeserver discovery and authentication flows, including server-advertised SSO;
- the SDK client and sync service lifecycle;
- the SDK's SQLite state and crypto stores;
- conversion from Matrix rooms and events into core snapshots and incremental updates;
- sending commands and reporting their authoritative state;
- encryption readiness and verification state.

Use matrix-rust-sdk's supported persistence and encryption facilities. Do not implement a competing ORM, crypto layer, sync engine, or general repository framework.

## Startup and synchronization target

The intended startup sequence is:

1. Open the SDK stores and construct a snapshot from local state.
2. Render cached rooms and recent messages immediately.
3. Start network sync in the background.
4. Translate sync changes into narrow incremental updates.
5. Reconcile local echoes, remote events, redactions, and decryption changes without replacing an entire timeline.

This is a target design, not current functionality.

## Encryption boundary

End-to-end encryption is a core product requirement, but it is not implemented at the bootstrap milestone. Encrypted rooms may only be declared supported after login persistence, crypto-store persistence, event decryption, encrypted sending, device trust behavior, recovery, and restart behavior have been verified. Sensitive values must not enter logs or UI snapshots unnecessarily.

## Calling boundary

Calling will be designed after messaging and encryption are dependable. Matrix calling involves MatrixRTC/Element Call interoperability and platform media concerns; it is not represented by a decorative button in the bootstrap. Its architecture and supported call types require a separate design decision and proof of compatibility.

## Cross-platform policy

macOS, Windows, and Linux are first-class targets. Pull requests must avoid platform-specific assumptions in core code. Platform checks run in CI; capabilities that require hardware, desktop portals, keychains, or media devices also need documented target-specific verification.

