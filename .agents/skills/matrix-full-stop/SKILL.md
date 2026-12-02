---
name: matrix-full-stop
description: Execute one authorized Matrix Workspace Client issue end to end through a review-ready pull request. Use when the agent should select or accept work, claim it, implement and verify it, review codebase health, push, follow CI/review, repair findings, mark it ready for review, and stop before merge.
---

# End-to-end execution

Compose the project skills to own a task without routine supervision. Do not
merge, release, deploy, purchase services, or enable auto-merge.

## Execute

1. Invoke `$matrix-plan-work`: read the active milestone, issues, and open PRs;
   select an unblocked, non-overlapping issue or refine the supplied one.
2. Invoke `$matrix-issue-to-pr`: claim it with an issue-numbered branch and linked
   draft PR, then implement the smallest complete outcome.
3. Invoke `$matrix-architecture` before coding and on the complete diff. Search
   before adding code, preserve one owner, refactor instead of stacking patches,
   and complete cleanup of everything introduced or superseded by the change.
   For visible UI work, also invoke `$matrix-ui` before implementation and during
   final visual review.
4. Invoke `$matrix-verify`: run `cargo xtask ci` and risk-appropriate runtime or
   integration checks. Record actual evidence and limitations.
5. Push coherent commits and keep the draft PR description complete and current.
   After the full local gate passes, mark it ready for review.
6. Invoke `$matrix-follow-pr`: inspect actual CI and review, fix actionable
   findings, rerun affected checks, push repairs, and repeat within bounded limits.
7. Update `docs/handoff.md`, the issue/PR, and workflow labels with exact state and
   next action. Leave the PR for human review.

## Autonomy and scope

Make routine technical decisions consistent with current architecture and issue
acceptance. Create actionable follow-up issues for reproducible bugs, missing
coverage, platform blockers, architecture problems, or disproportionate technical
debt. Do not expand product scope or invent release commitments.

Ask only when a product decision, missing access, external dependency, destructive
operation, or permission genuinely blocks the accepted outcome. While blocked,
continue independent work that does not conceal or bypass the blocker.

Use separate reviewer context only when the environment truly provides it. State
when review was self-review. Do not imply work continues after the active session
or that a bot/background worker exists unless one is actually configured.

## Stop condition

Stop at an open, non-draft, review-ready PR only when acceptance criteria are met
or remaining blocks are explicit; the complete diff and callers were
health-reviewed; relevant checks pass on the current diff; runtime/platform
limitations are recorded; CI and review have no unaddressed actionable findings;
obsolete code is removed; docs and handoff are current; and issue, branch,
commits, and PR link correctly.

A local pass, open PR, approval, merge, and release are different states. Human
control begins no later than merge.

This stop condition ends one issue-to-PR execution; it is not a default reason for
the orchestrating agent to idle. After handing off the review-ready PR, invoke
`$matrix-plan-work` for the next unblocked, non-overlapping issue when fewer than
two unmerged work PRs are open. Start independent work from `main`; stack only a
task that genuinely depends on the unmerged PR. Keep each issue on its own branch
and PR, continue following CI and review on both, and never cross the human-only
merge boundary.
