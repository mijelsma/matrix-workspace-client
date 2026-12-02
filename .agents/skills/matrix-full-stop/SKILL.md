---
name: matrix-full-stop
description: Execute one authorized Matrix Workspace Client issue end to end through verified integration. Until 0.1.0, use the temporary direct-main workflow; use a pull request only when explicitly required.
---

# End-to-end execution

Compose the project skills to own a task without routine supervision. Until the
product owner declares 0.1.0 reached, authorized work integrates directly on
`main` after verification. Do not release, deploy, purchase services, declare
0.1.0 reached, force-push, or delete `main`.

## Execute

1. Invoke `$matrix-plan-work`: read the active milestone, issues, and open PRs;
   select an unblocked, non-overlapping issue or refine the supplied one.
2. Mark the issue in progress, synchronize local `main` with `origin/main`, and
   implement the smallest complete outcome without unrelated work. Invoke
   `$matrix-issue-to-pr` instead only when the owner requests review, a product
   decision is unresolved, or the change should not enter `main` atomically.
3. Invoke `$matrix-architecture` before coding and on the complete diff. Search
   before adding code, preserve one owner, refactor instead of stacking patches,
   and complete cleanup of everything introduced or superseded by the change.
   For visible UI work, also invoke `$matrix-ui` before implementation and during
   final visual review.
4. Invoke `$matrix-verify`: run focused checks and risk-appropriate runtime or
   integration checks. Do not repeatedly run the complete gate during the current
   pre-0.1.0 development phase; record actual evidence and limitations.
5. Inspect the complete diff, then create a coherent Conventional Commit on
   `main` with the issue reference and push it after focused verification.
6. Automatic CI is paused until the owner restores it. Run the manual workflow
   only when requested. For an explicit PR with CI, invoke `$matrix-follow-pr`.
7. Update the issue and relevant handoff state with exact verification and next
   action. Close the issue only when its acceptance criteria are satisfied.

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

Stop only when acceptance criteria are met or remaining blocks are explicit; the
complete diff and callers were health-reviewed; focused checks pass on the
integrated commit; runtime/platform limitations and deferred full CI are recorded;
obsolete code is removed; relevant docs and
handoff are current; and issue and commit link correctly. For an explicit PR, use
the stricter review-ready stop condition in `$matrix-issue-to-pr` and
`$matrix-follow-pr`.

A local pass, a pushed `main` commit, green post-push CI, a 0.1.0 release, and a
deployment are different states. The owner retains release and deployment
control.

This stop condition ends one issue execution; it is not a default reason to idle.
Invoke `$matrix-plan-work` for the next unblocked issue, but do not interleave
unrelated unfinished changes in one worktree or commit. Before work beyond 0.1.0,
restore automatic CI and the recorded PR protection, then return this skill to
reviewed PR delivery.
