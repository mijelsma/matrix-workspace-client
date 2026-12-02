# Matrix Workspace Client: agent instructions

Build the existing Slack/Mattermost-inspired Matrix client. Work autonomously
inside approved scope, preserve unrelated local changes, and never weaken a
requirement or claim verification that did not happen.

## Hard rules

- Application logic and UI are Rust. Rendering is GPUI; Matrix integration is
  `matrix-rust-sdk`. Desktop and web remain required. Do not substitute the
  stack, add a JavaScript frontend, or introduce paid agent/model services
  without product approval.
- Keep domain and application code independent of GPUI and concrete
  infrastructure. UI code must not call Matrix SDK or ORM APIs directly.
- Search before adding code. Give behavior one clear owner; refactor an existing
  implementation when it fits. Do not add near-copies, workaround flags,
  speculative abstractions, forwarding layers, god objects, or dumping grounds.
- Keep one source of truth per state category. Separate ephemeral UI,
  application, persisted, and Matrix SDK-owned state. Own async cancellation,
  subscriptions, stale results, and cleanup; never block rendering.
- Let Matrix SDK own its stores. Put application-owned persistence behind
  infrastructure boundaries, with an established Rust ORM and versioned
  migrations only when relational storage is genuinely required.
- Never expose credentials, tokens, recovery material, encryption keys, or real
  decrypted messages. Never silently reset encryption identity or keys.
- Leave touched code cleaner. Before review, inspect the complete diff and
  affected callers; remove duplicate or superseded code, dead paths, unused
  items/dependencies, abandoned scaffolding, commented-out code, and stale docs.
  Do not hide unused code with `allow(dead_code)`.
- Explain non-obvious invariants, state transitions, async coordination,
  transactions, and protocol workarounds. Comments explain intent, not syntax.

Detailed architecture and health rules are in
[matrix-architecture](.agents/skills/matrix-architecture/SKILL.md) and
[docs/architecture.md](docs/architecture.md).

## GitHub workflow and authority

- GitHub Issues and Milestones are the sole planning system. Search issues and
  PRs before creating work; every non-trivial change needs one focused issue with
  outcome, scope, acceptance criteria, dependencies, exclusions, and verification.
- Use `feat/<issue>-description`, `fix/<issue>-description`,
  `refactor/<issue>-description`, or `chore/<issue>-description` from the correct
  base. Use Conventional Commits with `(#<issue>)` and open a linked draft PR to
  claim work when practical. One issue/topic per PR.
- Agents may create/update issues, labels, milestones, branches, commits, pushes,
  and draft PRs. A human decides merges, releases, deployments, paid services,
  and auto-merge. Never cross that boundary.
- Record reproducible bugs, missing acceptance coverage, separate architecture
  problems, material technical debt, and platform blockers as actionable issues.
  Include evidence and verification; do not file speculative spam.
- After every push, inspect actual CI and review results, fix actionable findings,
  and update the PR. Use bounded retries; never rerun an unchanged failure.

## Required checks

Before requesting review, run:

```sh
cargo xtask ci
```

This runs formatting, Clippy with warnings denied, workspace tests, skill/router
validation, stable-Rust WASM compilation, and Cargo dependency-boundary checks.
Platform compilation and runtime evidence remain distinct; follow
[matrix-verify](.agents/skills/matrix-verify/SKILL.md).
A green build does not prove maintainability: the explicit codebase-health review
above is also mandatory.

## Skill router

Read and follow the matching `SKILL.md`; compose them when the task spans phases.
These are project instructions, not application commands or guaranteed automatic
triggers. Discovery details are in [.agents/skills/README.md](.agents/skills/README.md).

| Work | Skill |
| --- | --- |
| Discover, refine, prioritize, or create issues | `matrix-plan-work` |
| Claim an issue and produce a verified draft PR | `matrix-issue-to-pr` |
| Design, refactor, dependency boundaries, health review | `matrix-architecture` |
| Automated tests, runtime checks, platform/Matrix evidence | `matrix-verify` |
| Follow a pushed PR through CI and review | `matrix-follow-pr` |
| Own one task end to end through review-ready PR | `matrix-full-stop` |

Maintain `README.md`, `CONTRIBUTING.md`, `docs/architecture.md`, the GitHub-backed
roadmap index, consequential decisions, and `docs/handoff.md`. Keep implemented,
compiled, runtime-verified, merged, and released status distinct.
