---
name: matrix-architecture
description: Design and review Matrix Workspace Client architecture and codebase health. Use for domain boundaries, GPUI or Matrix SDK integration, ownership and reuse, state, async lifecycles, persistence, security, refactoring, dependencies, or pre-PR maintainability review.
---

# Architecture and codebase health

Use pragmatic domain-driven design: identify concepts, invariants, ownership, and
reasons for change before choosing modules or abstractions.

## Mandatory stack and platform boundary

- Rust owns application logic and UI; GPUI renders it; `matrix-rust-sdk` owns
  Matrix protocol, sync, encryption, and SDK storage.
- macOS, Windows, Linux, and web are required. Minimal browser bootstrap code is
  acceptable, but no second JavaScript frontend or duplicated business logic.
- Do not substitute egui, Iced, Tauri, Electron, React, Flutter, a webview UI, or
  another framework without product approval.
- Pin one maintained, compatible GPUI/component family. Evaluate source,
  licensing, platform support, and complexity before adding dependencies.
- Keep interface decisions in the shared design tokens and components described by
  `docs/design/ui-direction.md`; screens must not grow private parallel palettes or
  near-identical interaction helpers. Apply `$matrix-ui` to visible UI changes.

## Dependency direction

| Layer | Owns | May depend on |
| --- | --- | --- |
| Domain | application concepts, invariants, behavior | standard/general-purpose Rust only |
| Application | use cases, orchestration, abstract ports | domain and abstract contracts |
| Infrastructure | Matrix SDK, persistence, platform services | application/domain contracts and concrete libraries |
| Presentation | GPUI views, entities, UI state, interaction | application use cases and presentation models |

Domain/application code stays independent of GPUI, Matrix SDK, ORM, and platform
APIs. UI code never calls Matrix SDK or ORM APIs directly. Translate SDK types at
meaningful boundaries; do not mechanically mirror every SDK type. Keep concrete
composition at explicit entry points.

Use idiomatic structs, enums, ownership, and composition. Add traits only at a
real substitution, infrastructure, or testing boundary—not one trait per struct.
Use explicit error types and intentional error translation; panics and silent
error swallowing are not normal production control flow.

## Organization, ownership, and reuse

- Give each significant public struct, enum, trait, or model a clearly named file
  when practical. Keep small private helpers and associated tests together.
- Keep modules, components, functions, and services cohesive. Do not split by an
  arbitrary line count or accumulate unrelated responsibilities.
- Search before adding behavior. One genuinely shared behavior has one clear
  owner. `utils`, `helpers`, `common`, and `manager` are not dumping grounds.
- Similar syntax does not prove shared semantics. Keep independently changing
  domain rules separate; avoid flag-heavy generic abstractions.
- Do not create god objects, hidden mutable globals, speculative layers, empty
  repositories/services, redundant wrappers, unnecessary forwarding layers,
  parallel old/new implementations, or fake production success paths.

## State and asynchronous work

- Define one source of truth for account, authentication, room, message, draft,
  and preference state. Separate persisted, application, and ephemeral UI state;
  derive views rather than maintaining conflicting mutable copies.
- Use GPUI entities, observation, actions, and rendering. Do not leak GPUI into
  domain/use-case code or introduce a competing UI state framework.
- Keep I/O, blocking calls, locks, and expensive computation outside render paths.
  Never hold a blocking lock across an async suspension point.
- Explicitly own cancellation, subscriptions, background tasks, stale-result
  rejection, and cleanup. Switching account/room or closing a view must not leak
  work or apply results to the wrong owner.
- Bound large variable-height timelines, preserve scroll/read position, and render
  only necessary content. Isolate multiple accounts' credentials, stores,
  encryption state, drafts, caches, and notifications.

## Persistence and security

- Respect Matrix SDK-owned stores and schemas. Do not modify or duplicate its
  message/crypto storage without demonstrated need.
- For real application-owned relational data, use an established Rust ORM and
  explicit versioned migrations behind infrastructure boundaries. Do not add a
  database just to satisfy a pattern. Test migrations and transactional rules.
- Model desktop/browser persistence differences explicitly. Preserve sessions,
  drafts, settings, and data through upgrades; destructive changes require the
  applicable approval.
- Use platform-appropriate secure storage. Never put tokens, credentials,
  recovery material, encryption keys, or real decrypted content in code, logs,
  issues, fixtures, screenshots, or docs. Redact diagnostics.
- Missing encryption keys are a recovery state, not permission to reset identity,
  discard history, or claim success.

## Mandatory health gate

Before adding code:

1. Search for existing behavior, helpers, components, and abstractions.
2. Identify the correct domain and owner.
3. Extend or refactor the existing owner when appropriate.
4. Reject near-copies created to avoid understanding or improving existing code.

During implementation, maintain explicit dependencies. If the design no longer
fits, refactor it rather than add workaround flags or another exception. Practice
boy scouting: fix relevant nearby naming, duplication, error handling, stale
comments, and structure while keeping unrelated cleanup proportional.

Before review:

1. Inspect the complete diff and affected callers.
2. Search for duplicate helpers and superseded implementations.
3. Remove unreachable code, unused items/imports/dependencies, abandoned
   scaffolding, commented-out implementations, and stale docs.
4. Remove temporary compatibility paths unless compatibility genuinely requires
   them; link a concrete removal condition.
5. Update tests and documentation to the final design.
6. Do not silence dead-code warnings to keep unused code around.
7. Record larger unrelated work as a focused GitHub issue.

A green build cannot prove ownership, cohesion, absence of semantic duplication,
or a complete refactor. Review these explicitly and do not mark ready while known
duplication, dead code, or unfinished refactoring introduced by the change remains.

## Documentation and comments

Comment non-obvious invariants, state transitions, async coordination,
transactions, protocol constraints, and surprising workarounds. Explain intent,
not syntax. Document public contracts and consequential decisions; keep docs and
comments accurate after refactoring.
