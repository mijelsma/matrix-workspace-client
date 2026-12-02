# Current handoff

## Active workflow change

- Issue: [#39 Run full CI when a pull request is ready for review](https://github.com/mijelsma/matrix-workspace-client/issues/39)
- Branch: `chore/39-tiered-ci`
- Pull request: [#40](https://github.com/mijelsma/matrix-workspace-client/pull/40), marked ready for review by the implementing agent.
- Implementation commit: `a837d97`; later commits only reconcile this handoff.

The change adds `cargo xtask fast` for draft feedback, keeps `cargo xtask ci` as
the required local pre-review gate, and runs the existing full macOS/Linux/Windows
jobs only after a pull request is ready. Agent instructions now require the agent
to move a locally verified draft to ready-for-review and follow full CI while
leaving merge and auto-merge to a human.

## Verification

- `cargo xtask fast` passed formatting, native workspace compilation,
  dependency-boundary checks, and project skill/router validation.
- `cargo xtask ci` passed formatting, Clippy with warnings denied, 13 tests,
  dependency-boundary and skill/router checks, and stable WASM library
  compilation.
- The workflow YAML parsed successfully with Ruby Psych.
- Draft CI [run 46916068261](https://github.com/mijelsma/matrix-workspace-client/actions/runs/46916068261)
  passed `Fast gate` in 46 seconds and skipped the full repository and platform
  jobs as intended.
- `Fast gate` is now a required `main` status check alongside `Repository gate`,
  `Check ubuntu-latest`, and `Check windows-latest`.
- The ready transition started full CI
  [run 46916340990](https://github.com/mijelsma/matrix-workspace-client/actions/runs/46916340990)
  on `a837d97`. Linux and Windows passed before the subsequent handoff push
  cancelled the remaining jobs through the workflow concurrency rule, proving the
  ready event activates the full platform matrix. Pushing this corrected handoff
  on the already-ready PR must run all four named checks on the final head.

No product, UI, Matrix, persistence, security, or runtime behavior changed. The
implementation context completed self-review; no independent review has been
claimed.

## Baseline and next action

Earlier workflow PR #35 and UI foundation PR #37 are merged into `main`; the old
handoff that described them as open drafts was removed as stale.

After this handoff commit is pushed, inspect all four checks and review comments
on PR #40. Repair actionable failures within the PR and return it to ready state.
When the current head is green and has no unresolved findings, stop for the human
merge decision. Do not enable auto-merge or merge the PR.
