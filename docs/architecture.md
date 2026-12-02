# Architecture

## Goals and current state

Matrix Workspace Client is a Rust/GPUI workspace client for macOS, Windows,
Linux, and web. It should render cached work promptly, synchronize incrementally,
and remain responsive with large histories. GPUI renders application-owned state;
it does not own Matrix protocol state.

Currently `crates/core` contains deterministic workspace domain snapshots and
`crates/app` renders a native demonstration shell. Matrix connectivity, login,
SDK persistence, encryption, sending, browser startup, and release packaging are
not implemented or runtime-verified.

## Dependency direction

```text
presentation (GPUI) ---> application use cases ---> domain
          infrastructure adapters --------^          ^
          (Matrix SDK, persistence, platform services)
```

| Layer | Responsibility | Restriction |
| --- | --- | --- |
| Domain | application concepts, invariants, behavior | no GPUI, Matrix SDK, ORM, or platform API |
| Application | use cases, orchestration, abstract ports | no concrete adapters |
| Infrastructure | Matrix SDK, persistence, platform integration | implements application contracts |
| Presentation | GPUI views/entities, interaction, UI state | no direct Matrix SDK or ORM calls |

The UI and future adapters may depend on application/domain contracts. Translate
SDK types at meaningful boundaries and keep concrete wiring in explicit entry
points. The executable dependency rule is checked by `cargo xtask architecture`;
cohesion, semantic duplication, and correct ownership still require review.

## Current crates

### `crates/core`

Plain Rust domain types for workspace, room, and message snapshots. It has no GUI,
networking, storage, or Matrix dependency. Its behavior is deterministic and unit
tested.

### `crates/app`

GPUI presentation and executable. GPUI Kit supplies the compatible GPUI family.
The current fixed-height virtual list bounds rendering, but does not yet prove the
required variable-height timeline, text selection, composer input, accessibility,
responsive behavior, or browser runtime.

### `xtask`

Repository automation. `cargo xtask ci` runs formatting, Clippy, tests,
skill/router validation, stable WASM compilation for the web-capable app library,
and dependency-boundary checks. It must run real commands and fail loudly; it is
not a substitute for runtime evidence or focused architecture review.

## Planned application and Matrix boundaries

Application use cases will own commands and lifecycle orchestration through ports.
A Matrix infrastructure crate will own the `matrix-sdk` client, homeserver
discovery and authentication, sync, encryption state, SDK stores, and translation
to application/domain updates. It must not expose SDK room/event types to GPUI.

The intended startup sequence is:

1. Open SDK-owned stores and restore the session securely.
2. Build an application snapshot from local state.
3. Render cached rooms and recent messages.
4. Start sync outside the render path.
5. Apply narrow updates for events, pagination, local echo, redaction, and
   decryption without replacing whole timelines.

This is target architecture, not current functionality.

## State and async lifecycle

Each account, authentication session, room, message, draft, and preference kind
has one source of truth. Persisted state, application state, ephemeral UI state,
and Matrix SDK-owned state stay separate. UI views derive presentation data rather
than maintaining competing copies.

GPUI entities, observation, and actions own view lifecycles. Matrix I/O and
expensive work execute outside rendering. Task, subscription, cancellation, and
stale-result ownership must be explicit so switching account/room or closing a
view cannot leak work or update the wrong owner. Large variable-height timelines
need bounded rendering and deliberate scroll/read-position preservation.

## Persistence and security

Matrix SDK owns its state and crypto stores; application code does not modify its
schemas or duplicate crypto/message storage. Real application-owned relational
data uses an established Rust ORM and versioned migrations behind infrastructure
boundaries only when required. Native and browser adapters may differ without
duplicating domain behavior.

Use platform-appropriate secure storage for tokens, credentials, recovery data,
and encryption material. Never log or put real secrets/decrypted user messages in
source, tests, tickets, screenshots, or docs. Missing keys are a visible recovery
state, never permission to reset identity or claim recovered history.

## Codebase health

Before adding code, search for the current behavior and owner. Extend or refactor
that owner rather than creating a near-copy. Complete refactors by updating
callers, tests, and docs and removing superseded paths, unused dependencies,
abandoned scaffolding, dead code, and stale comments. Temporary compatibility
paths need a genuine requirement and a linked removal condition.

The mandatory detailed gate, including ownership, reuse, comments, boy scouting,
and pre-review cleanup, lives in
[matrix-architecture](../.agents/skills/matrix-architecture/SKILL.md).

## Cross-platform evidence

CI compiles native code on macOS, Windows, and Linux and compiles the library for
`wasm32-unknown-unknown`. Compilation is not runtime verification. Browser input,
storage, workers, notifications, and accessibility; desktop keychains, portals,
notifications, media, signing, packaging, and updates all require explicit
target-specific evidence recorded in issues and PRs.
