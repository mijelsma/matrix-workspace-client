---
name: matrix-issue-to-pr
description: Claim and implement one Matrix Workspace Client GitHub issue as a focused, verified, review-ready pull request. Until 0.1.0 this is the explicit review path, not the default authorized-agent integration path.
---

# Issue to review-ready pull request

Own one issue and one coherent topic. Use this path when the owner requests a PR,
a product decision is unresolved, the change should not enter `main` atomically,
or the contributor lacks direct authority. Stop before merge, release, or
deployment.

## 1. Confirm and claim

1. Read `AGENTS.md`, the entire issue and comments, linked dependencies, the
   matching architecture/verification docs, and open PRs.
2. Confirm the issue is unblocked and not already owned by an overlapping PR.
3. Inspect the worktree and preserve unrelated edits, including intentional
   deletions. Start from the correct base.
4. Create `feat/<issue>-description`, `fix/<issue>-description`,
   `refactor/<issue>-description`, or `chore/<issue>-description`.
5. Apply `status: in progress`. Open a linked draft PR early when practical so
   ownership is visible; otherwise create it immediately after the first coherent
   verified commit.

For UI work, read and apply `$matrix-ui` and `docs/design/ui-direction.md` before
coding. Put visual and interaction acceptance criteria in the issue or PR rather
than treating a compiling screen as complete.

## 2. Run the codebase-health gate before coding

- Search with `rg` for existing behavior, helpers, components, ports, services,
  tests, and documentation.
- Identify the correct domain/layer and current owner.
- Extend or refactor the owner when appropriate. Do not create a slightly
  different copy to avoid understanding the existing design.
- Read `$matrix-architecture` before changing boundaries, state, persistence,
  async ownership, dependencies, or significant public types.

## 3. Implement a coherent outcome

- Keep responsibilities and dependencies explicit. Refactor when the design no
  longer fits instead of stacking flags, wrappers, forwarding layers, or special
  cases.
- Keep genuinely distinct domain rules separate; do not force them into a
  flag-heavy abstraction.
- Add deterministic tests for observable behavior. Add comments only for
  meaningful intent, invariants, coordination, or constraints.
- Keep scope proportional. Record larger unrelated findings using
  `$matrix-plan-work`; do not leave a TODO for work required by this issue.
- Use Conventional Commits such as `chore(workflow): add project checks (#3)`.

## 4. Review the finished design

Inspect the complete diff and affected callers. Search for and remove superseded
implementations, duplicate helpers, unreachable code, unused functions/types/
imports/dependencies, abandoned scaffolding, commented-out implementations, and
stale documentation. Do not add `allow(dead_code)` to preserve unused work.

Update callers, tests, and docs to the final design. Temporary compatibility code
requires a real compatibility need and a linked removal condition. Run
`$matrix-architecture` explicitly; a passing build does not prove maintainability.

## 5. Verify and prepare the pull request

Use `$matrix-verify` to select risk-appropriate checks. At minimum run:

```sh
cargo xtask ci
```

Record exact results and limitations. Push coherent commits and open/update the
draft PR with:

- `Closes #<issue>` only when the PR fully resolves it; otherwise `Part of #...`;
- outcome and important design choices;
- automated and manual verification actually performed;
- reused components/helpers;
- every introduced abstraction or dependency and why it exists;
- obsolete code removed;
- remaining architectural debt linked to a concrete issue;
- security/privacy impact and explicit non-goals.

For visible UI changes, include representative synthetic-data screenshots when
possible and distinguish headless rendering from actual visual/interaction review.

Once the complete local gate passes on the current head, mark the pull request
ready for review and invoke `$matrix-follow-pr` so the ready-only full CI and
review results are handled. If an actionable failure requires another repair,
return the pull request to draft until the repaired head passes the local gate.
Do not call self-review independent review, and never merge, enable auto-merge,
publish, release, or deploy.
