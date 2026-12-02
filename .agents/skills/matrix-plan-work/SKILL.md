---
name: matrix-plan-work
description: Discover, create, refine, and prioritize GitHub work for Matrix Workspace Client. Use when selecting the next issue, reconciling roadmap scope, triaging a report, recording a discovery, or checking dependencies and duplicate work.
---

# Plan and triage work

Use GitHub Issues and Milestones as the only active planning system. Turn approved
product scope and engineering evidence into reviewable work without inventing
deadlines or creating duplicate tickets.

## Inspect before changing planning

1. Read `AGENTS.md`, `docs/roadmap.md`, the active milestone, open and recently
   closed issues, and open PRs.
2. Search titles, bodies, comments, and linked PRs for the capability or failure.
3. Check whether another issue already owns the behavior or an epic explicitly
   covers it. Add evidence there when that keeps one clear owner.
4. Check dependencies and whether the proposed outcome can be reviewed
   independently. Split combined concerns such as calling and screen sharing.
5. Preserve unrelated planning and historical records. Do not copy items into a
   second planning system or delete old remote records during migration.

## Write actionable issues

Use normal outcome-focused titles. Do not put a release number in the title merely
to indicate scheduling; assign the GitHub Milestone instead. Every near-term issue
must state:

- context and intended user or engineering outcome;
- the smallest coherent scope and explicit non-goals;
- observable acceptance criteria;
- dependencies as `Depends on #<number>` and blockers with evidence;
- relevant stack, security, architecture, and platform constraints;
- automated and manual verification expectations.

Future epics may be coarser, but their checklists must explicitly cover the agreed
features and link child issues when those exist. Unscheduled work stays without a
milestone; never invent a release commitment.

## Create discovered work

Create or update an issue when there is concrete evidence of:

- a reproducible bug;
- missing acceptance or verification coverage;
- an architectural problem that cannot be fixed proportionally in the active PR;
- significant technical debt with a defined removal outcome;
- a platform blocker or unresolved technical decision.
- a concrete design inconsistency or missing interaction/state that cannot be
  corrected proportionally in the active UI change.

Include reproduction or source evidence, expected behavior, scope, and how the
result will be verified. Do not file vague ideas, duplicated reports, or a ticket
for trivial cleanup that belongs in the touched change.

## Labels and priority

Use only the documented small taxonomy:

- one `type:` label: `feature`, `bug`, `chore`, `epic`, or `discovery`;
- the smallest useful set of `area:` labels;
- at most one `priority:` label when ordering is agreed;
- one workflow label when useful: `status: ready`, `status: in progress`, or
  `status: blocked`.

Milestones express approved release scope. Priority is not a deadline. Update
workflow state only when the issue's actual state changes.

## Select executable work

Choose an unblocked issue in the active milestone whose dependencies are present
and whose acceptance criteria are clear. Prefer the highest agreed priority, then
the smallest coherent issue number. Do not start overlapping work already claimed
by an open draft PR. Route implementation to `$matrix-issue-to-pr`.

## Planning completion check

Before stopping, confirm that no duplicate was created, the issue has a clear
owner and milestone/backlog placement, dependencies are linked, acceptance and
verification are testable, and scope changes requiring product approval remain
explicitly undecided.
