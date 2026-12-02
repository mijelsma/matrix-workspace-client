# Contributing

Thank you for helping build Matrix Workspace Client.

## Development flow

1. Select or create a focused GitHub issue. Search existing issues and PRs first; keep one independently reviewable outcome per issue.
2. Create `feat/<issue>-<short-kebab-description>`, `fix/<issue>-<short-kebab-description>`, `refactor/<issue>-<short-kebab-description>`, or `chore/<issue>-<short-kebab-description>` from the correct base branch.
3. Open a linked draft pull request as soon as the branch has a coherent commit. Use `Closes #...` only when the PR fully resolves the issue.
4. Implement the smallest complete change. Use `cargo xtask fast` during draft iteration and multiple commits when they make the reasoning easier to review.
5. Run `cargo xtask ci` and relevant runtime verification, then mark the pull request ready for review.
6. Inspect the full ready-state CI and review results, repair actionable findings, and let a human merge.

GitHub Issues and Milestones are the sole planning system. Milestones 0.1.0 through 0.5.0 hold agreed release scope; unscheduled features remain backlog issues without an invented milestone. Agents may create and update issues, labels, milestones, branches, commits, pushes, and draft or ready pull requests. A human decides merges, releases, deployments, paid services, and auto-merge.

## Commit messages

Use Conventional Commits with the GitHub issue number, for example:

```text
feat(matrix): add cached room boundary (#42)
```

Keep commits coherent. A commit should build and test whenever practical; temporary broken commits must be fixed before review.

## Pull-request quality bar

A reviewer must be able to answer:

- What user or engineering outcome changes?
- Why does this design fit the documented boundaries?
- How was it tested?
- What is deliberately left for later?
- Does the change introduce security or privacy risk?
- Which existing components were reused, why any new abstraction exists, and what obsolete code was removed?
- Was the complete diff reviewed for duplication, dead code, abandoned scaffolding, stale docs, and unfinished refactoring?

The detailed rules are in [AGENTS.md](AGENTS.md), [docs/architecture.md](docs/architecture.md), and the focused [.agents/skills](.agents/skills/README.md). A green build is required but does not replace codebase-health review.
