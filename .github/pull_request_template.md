## Outcome

Link the issue with `Closes #...` only when this PR fully resolves it; otherwise use `Part of #...`. Describe the user or engineering outcome.

## Design

Explain important choices and how the change respects the architecture boundaries.

## Verification

- [ ] `cargo xtask ci`
- [ ] Relevant manual behavior verified and documented

List exact commands, targets, and runtime scenarios. Mark unverified platform behavior explicitly.

## Codebase health

- Reused components/helpers:
- New abstractions/dependencies and why:
- Obsolete or superseded code removed:
- Remaining architectural debt (link an issue, or write None):

Confirm the complete diff and affected callers were reviewed for ownership, duplication, dead code, unused dependencies, abandoned scaffolding, and stale documentation. A green build alone is insufficient.

## Security and privacy

Describe effects on authentication, encryption, secrets, local data, logs, or network traffic. Write `None` when not applicable.

## Deferred work

List explicit non-goals and follow-up issues.
