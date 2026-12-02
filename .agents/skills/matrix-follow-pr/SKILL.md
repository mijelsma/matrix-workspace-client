---
name: matrix-follow-pr
description: Follow an explicitly requested Matrix Workspace Client pull request through actual CI and review. Use after a PR push to inspect checks and comments, fix actionable findings, rerun affected verification, push repairs, and leave the pull request ready for human review.
---

# Pull-request follow-through

Until 0.1.0, authorized agent work normally uses the direct-`main` path in
`$matrix-full-stop`. Apply this skill when an explicit PR exists.

Do not stop merely because a branch was pushed or a draft PR exists. Follow actual
checks and review findings to a stable, review-ready state; never merge.

## Inspect current state

1. Confirm the PR, head branch, linked issue, draft state, and latest commit.
2. Run `cargo xtask ci` locally if it has not passed on that exact diff.
3. Inspect actual check results with `gh pr checks <number>`. Use bounded waiting
   such as `gh pr checks <number> --watch --interval 60` when jobs are pending.
4. Read review decisions, inline comments, and relevant issue/PR conversation.
   Do not claim independent review when no separate reviewer context exists.
5. For visible UI changes, apply `$matrix-ui`: inspect supplied screenshots and
   runtime evidence against `docs/design/ui-direction.md`, and flag unexplained
   token/component divergence, missing narrow behavior, or unverified interaction.

Do not post repetitive status comments. Do not rerun an unchanged failing job.

## Triage findings

Classify each result as:

- actionable defect in the PR;
- flaky or infrastructure failure with evidence;
- unrelated pre-existing failure;
- product/architecture decision requiring the owner;
- non-actionable or already resolved feedback.

For an actionable defect, reproduce locally where possible, fix the root cause,
and add or adjust a meaningful regression test. Apply `$matrix-architecture` to
review whether the repair adds duplication, wrappers, flags, dead code, or an
unfinished refactor. Never weaken a test or lint to obtain green status.

## Repair loop

1. Implement a focused repair and inspect the complete diff.
2. Run the affected checks, then `cargo xtask ci` before the next review-ready push.
3. Commit coherently with the issue reference and push.
4. Reinspect CI and new review findings on the new commit.

Use bounded retries. Two repeated failures with the same external cause are enough
to stop automatic retrying: capture the exact job, error, URL, attempted remedies,
and required next action. Continue independent in-scope work only when it does not
hide the blocker.

## Update and hand off

Keep the PR description accurate: actual verification, reused components,
introduced abstractions/dependencies and rationale, obsolete code removed,
security impact, explicit non-goals, and linked architectural debt. Resolve
conversations only when the finding is actually addressed.

Leave the PR draft while work or actionable failures remain. After the complete
local gate passes, repository convention requires the agent to mark it ready for
review and follow the resulting full CI. Return it to draft if an actionable
failure requires repair, then repeat the gate before marking it ready again.
Marking ready is not a merge. Human maintainers decide merge, release, deployment,
and auto-merge.
