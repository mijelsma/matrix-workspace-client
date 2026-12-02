# Contributing

Thank you for helping build Matrix Workspace Client.

## Development flow

1. Select or create a GitHub issue. Keep one independently reviewable outcome per issue.
2. Create `issue/<number>-<short-kebab-description>` from `main`.
3. Implement the smallest complete change. Use multiple commits when they make the reasoning easier to review.
4. Run the required checks documented in the README.
5. Open a pull request using the repository template. Link it with `Closes #<number>` only when the PR fully resolves the issue.
6. Address review feedback and let a human merge.

Windshift may be used as the planning board, while GitHub issues, branches, pull requests, checks, and review remain the delivery record. A Windshift item should link its GitHub issue rather than duplicate technical acceptance criteria.

## Commit messages

Use a concise imperative subject, for example:

```text
Add cached room repository boundary
```

Keep commits coherent. A commit should build and test whenever practical; temporary broken commits must be fixed before review.

## Pull-request quality bar

A reviewer must be able to answer:

- What user or engineering outcome changes?
- Why does this design fit the documented boundaries?
- How was it tested?
- What is deliberately left for later?
- Does the change introduce security or privacy risk?

The detailed code and architecture rules are in [AGENTS.md](AGENTS.md).

