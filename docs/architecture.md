# Architecture

## Goals and current state

Matrix Workspace Client is a Rust/GPUI workspace client for macOS, Windows,
Linux, and web. It should render cached work promptly, synchronize incrementally,
and remain responsive with large histories. GPUI renders application-owned state;
it does not own Matrix protocol state.

In the current implementation, `crates/core` contains deterministic workspace
domain snapshots and application ports, `crates/app` renders the shared GPUI
workspace, `crates/matrix` implements discovery, password authentication, native
session restoration, and platform-specific persistent SDK stores, and
`crates/shell` composes the concrete desktop/web executable. Browser session
restoration, sync, sending, production encryption/recovery, and release packaging
are not implemented or verified.

Reconfirm this snapshot against the current commit when starting work. These
documents are not independent verification of code, skill implementations, or CI.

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

Inspect the check's actual implementation before relying on its coverage. A
Cargo dependency check must not be presented as proof of all module-level,
transitive, runtime, or semantic boundaries unless it actually checks them.

## Current crates

### `crates/core`

Plain Rust domain types for workspace, room, and message snapshots plus
application-owned infrastructure ports and SDK-independent results. It has no
GUI, networking, storage, or Matrix dependency. Its behavior is deterministic
and unit tested.

### `crates/app`

GPUI presentation. GPUI Kit supplies the compatible GPUI family. The workspace
uses a bounded virtual list with estimated variable row heights, selectable GPUI
Kit text, real input controls, and shared desktop/narrow layouts. It invokes only
application-owned ports; concrete adapters are injected by the shell. Headless
tests and macOS visual inspection cover a representative slice. A workspace-level
interaction test now proves drag selection and clipboard copy plus Shift+Enter,
multiline Unicode/emoji input, and text-composition commit through the real
components. Served Chrome evidence proves visible drag selection and preserves the
exact composed value in its platform textarea. A real 1,000-message interaction
test proves the shared variable-height list mounts only a small visible range,
releases old rows after a deep scroll, and retains that range across an ordinary
rerender. Channel navigation reuses GPUI Kit's button behavior for Tab/Shift+Tab
traversal plus Enter/Space activation instead of owning custom keyboard state.
Cross-room and persisted read-position restoration, browser shortcut copy, full
workspace keyboard traversal, manual platform-IME coverage, and broader
accessibility behavior remain unproven. The WASM shell registers one shared Noto
Sans CJK collection so timeline and input components use the same fallback path.
Native targets continue to use platform fonts; no presentation component owns its
own CJK override.

### `crates/matrix`

Matrix SDK infrastructure. Its discovery adapter resolves a server name or secure
homeserver URL, follows Matrix client discovery, validates supported protocol
versions, and translates advertised password/SSO identity providers into
application-owned values. One account-session adapter owns password login and the
active SDK client. On native targets, it transfers a successful session into an
encrypted SQLite SDK store, keeps the token record and store passphrase in the OS
credential service, and restores that same store at startup. In the browser, a
minimal origin-local record reopens the same encrypted IndexedDB SDK store after a
reload. The crate rejects URL credentials and does not sync or expose SDK
event/room types. Native tests use local synthetic servers; a public homeserver
probe is manual evidence, not an availability guarantee.

### `crates/shell`

Desktop and browser composition root. It owns concrete wiring between the GPUI
presentation and Matrix infrastructure, while direct Matrix SDK and ORM
dependencies are rejected by the architecture check.

### `xtask`

Repository automation. `cargo xtask fast` runs formatting, native workspace
compilation, skill/router validation, and dependency-boundary checks for draft
feedback. Before review, `cargo xtask ci` additionally runs Clippy, tests, and
stable WASM compilation for all workspace libraries. Both commands must run
real checks and fail loudly; neither substitutes for runtime evidence or focused
architecture review.

Skill validation must distinguish parseable files and valid router links from
actual workflow behavior. Issue-to-PR and end-to-end procedures must apply
architecture/health and verification gates on every implementation, plus the UI
gate whenever presentation changes. PR follow-through must reapply affected gates
after repairs.

## Planned application and Matrix boundaries

Application use cases will own commands and lifecycle orchestration through ports.
The Matrix infrastructure crate owns `matrix-sdk` and the initial homeserver probe;
it also owns authentication, native session restoration, and SDK stores, and will
own sync, encryption state, and translation to application/domain updates as those
focused slices are implemented. It must not expose SDK room/event types to GPUI.

The intended startup sequence is:

1. Open SDK-owned stores and restore the session securely.
2. Build an application snapshot from local state.
3. Render cached rooms and recent messages.
4. Start sync outside the render path.
5. Apply narrow updates for events, pagination, local echo, redaction, and
   decryption without replacing whole timelines.

The first step is implemented for native and browser targets. The remaining
startup sequence is target architecture rather than current functionality.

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

Native session metadata, access/refresh tokens, and the per-account SDK-store
passphrase are serialized into the platform credential service through `keyring`;
the SDK owns the encrypted SQLite store beneath the application data directory.
Credential-service access runs off the GPUI/render path. Records use validated,
hashed account/store identifiers so serialized data cannot select an arbitrary
filesystem path.

Browser session metadata, access/refresh tokens, and the IndexedDB store
passphrase are held in `localStorage` under the application's origin; Matrix SDK
state remains in its encrypted IndexedDB databases. This preserves a session
across reloads but is not equivalent to an operating-system keychain: malicious
same-origin script can read both the record and passphrase. Secrets must never be
rendered into the DOM/accessibility tree or emitted to logs and errors. Clearing
the origin's site data removes all application data for that origin. Missing or
corrupt records produce a signed-out/error state and are not silently deleted or
replaced.

Ordinary desktop sign-out first persists a non-secret locator containing the
validated hashed account/store identity, then attempts Matrix remote logout,
removes the local session credential record, and drops the active client while
retaining the account-specific encrypted SDK store. A failed/revoked/offline
remote request is reported as unconfirmed even when local sign-out succeeds.
Desktop removal is a separate explicitly confirmed application operation: it is
available only while signed out, reconstructs the path beneath the fixed SDK-store
root from that locator, rejects corrupt identities and symlinks, runs deletion off
the render path, and retains the locator after failure so a retry stays scoped to
the same store. Missing store data is an idempotent success.

Browser sign-out applies the same retained-locator invariant. Its confirmed
removal deletes only the current account's six Matrix SDK 0.20 IndexedDB databases:
the base store, state, crypto metadata, crypto, event cache, and media databases.
The exact names are centralized and covered by tests because the SDK does not
expose a production database-deletion API; they must be reverified whenever the
SDK is upgraded. If another tab blocks deletion, the confirmed operation remains
pending until that handle closes instead of reporting false success. Partial
failure retains the locator for a scoped retry, and missing databases are an
idempotent success. This differs from browser site-data clearing, which removes
all data owned by the application origin.

## Codebase health

This gate applies to every feature and bug fix, not only tasks explicitly called
architecture or refactoring work. Read and apply `matrix-architecture` and
`matrix-verify` for every implementation, and `matrix-ui` for UI changes.

Before adding code, search for the current behavior and owner. Extend or refactor
that owner rather than creating a near-copy. Complete refactors by updating
callers, tests, and docs and removing superseded paths, unused dependencies,
abandoned scaffolding, dead code, and stale comments. Temporary compatibility
paths need a genuine requirement and a linked removal condition.

Use cohesive modules and one significant public type per clearly named file;
associated implementations, small private supporting types, and related tests may
stay together. Prefer maintained packages and reuse appropriate GPUI components
and SDK facilities before introducing custom infrastructure.

The PR must briefly explain reuse, justified new abstractions/dependencies,
obsolete code removed, and remaining debt with issue links. Known duplication,
dead code, or incomplete refactoring introduced by the change blocks review
readiness. Review must explicitly identify self-review versus independent review.

The mandatory detailed gate, including ownership, reuse, comments, boy scouting,
and pre-review cleanup, lives in
[matrix-architecture](../.agents/skills/matrix-architecture/SKILL.md).

## Cross-platform evidence

The handoff reports native CI compilation on macOS, Windows, and Linux, plus a
library build for `wasm32-unknown-unknown`. Reconfirm the workflow and commit before
repeating these as current results. Compilation is not runtime verification.
Browser input, storage, workers, notifications, and accessibility; desktop
keychains, portals,
notifications, media, signing, packaging, and updates all require explicit
target-specific evidence recorded in issues and PRs.

### Foundation acceptance

Keep these evidence categories separate in foundation issues and PRs:

- Native compilation per target, and execution on each tested platform.
- A browser entry point that is built, served, and actually starts the app.
- Shared Rust/GPUI rendering at desktop and narrow viewport sizes.
- Variable-height timeline scrolling and position preservation.
- Message selection/copy, multiline Unicode input, keyboard/focus behavior, and
  IME verification on supported target environments.
- A real Matrix discovery/authentication path, with the test environment stated.
- Target-specific evidence for required SDK encryption and persistence behavior.

An app-library build proves none of the browser startup or user-journey criteria
by itself. Missing runtime/integration evidence remains pending or blocked; do not
close the parent foundation issue solely because CI is green.

### Updates in 0.1.0

The release requires a working update experience, not only packaging scaffolding:
check and announce availability, select stable or preview as configured, let the
user initiate installation and restart, verify artifacts where applicable, and
preserve session/application data. Demonstrate an update between distinct builds
for each supported delivery mechanism. Document Linux/package-specific behavior
and the web new-version/reload flow. Missing signing credentials or target runtime
evidence must be tracked explicitly rather than weakening acceptance.
