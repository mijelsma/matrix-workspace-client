# Current handoff

## Last reported execution

This records the previous agent's handoff. This documentation revision does not
independently verify repository/remote state, checks, or runtime. Confirm the
current branch, commit, PR state, and CI before resuming.

- Active issue: [#3 Establish the GitHub-native agent workflow](https://github.com/mijelsma/matrix-workspace-client/issues/3)
- Branch: `chore/3-agent-workflow`
- Pull request: [draft #35](https://github.com/mijelsma/matrix-workspace-client/pull/35)
- Reported completed: concise `AGENTS.md` router; six project skills validated
  during the workflow implementation; mandatory
  codebase-health gate; `cargo xtask ci`; CI integration; GitHub-only templates,
  contribution docs, milestones, labels, release epics, and unscheduled backlog.
- Local verification: `cargo xtask ci` passed formatting, Clippy with warnings
  denied, 10 tests, dependency-boundary rules, and stable WASM library compilation.
- CI verification: [run 46898488639](https://github.com/mijelsma/matrix-workspace-client/actions/runs/46898488639)
  passed the repository gate on macOS and workspace compilation on Windows and
  Linux for commit `d0bf44e`.
- Runtime limitations: no browser, Windows, or Linux runtime was exercised; no
  Matrix homeserver behavior was changed or tested by this workflow-only issue.
- Remote records: historical Windshift records and credentials were not changed
  or deleted. Active repository instructions contain no Windshift dependency.
- Review findings: none submitted as of the previous handoff. This does not
  establish that independent review occurred.
- Reported workflow blockers: none known at that time. Product/runtime gaps
  remain explicit in `docs/architecture.md` and the foundation issues.

## Active stacked UI implementation

- Active issue: [#36 Establish the workspace UI design foundation](https://github.com/mijelsma/matrix-workspace-client/issues/36), a focused child slice of #4.
- Branch and implementation commit: `feat/36-workspace-design-foundation` at
  `107aa49`, stacked on `chore/3-agent-workflow` without changing draft #35.
- Pull request: [draft #37](https://github.com/mijelsma/matrix-workspace-client/pull/37),
  base `chore/3-agent-workflow`. It remains open and unmerged.
- Implemented: concrete UI direction and feedback questions; shared tokens and
  GPUI components; explicit presentation/demo boundary; responsive desktop/narrow
  workspace; real multiline composer; selectable message text; bounded estimated
  variable-height rows; component gallery; synthetic screenshots; and the seventh
  routed project skill, `matrix-ui`.
- Local verification: `cargo xtask ci` passed formatting, Clippy with warnings
  denied, 13 tests, project skill/router validation, dependency-boundary checks,
  and stable WASM library compilation.
- Runtime evidence: the actual macOS app was visually inspected in desktop
  (1180 x 832), narrow (620 x 812), and gallery (1040 x 852) modes. Headless GPUI
  tests exercised rendering, composer focus and Unicode input, room selection,
  accessible labels, and gallery states.
- CI verification: [run 46909289534](https://github.com/mijelsma/matrix-workspace-client/actions/runs/46909289534)
  passed the macOS repository gate in 4m54s, Ubuntu compilation in 2m06s, and
  Windows compilation in 2m46s for commit `107aa49`.
- Remaining limitations: no browser startup, Windows/Linux runtime, manual IME,
  complete keyboard traversal, copy/selection, hover behavior, or large-history
  scroll restoration was exercised. Sending, Matrix integration, production
  threads, and customization remain owned by #2/#7/#11/#23.
- Review: the implementing context completed the mandatory self-review; no
  independent human review or submitted finding exists yet.

## Instruction reconciliation

- The updated `AGENTS.md`, architecture, roadmap, and previous handoff content
  were reloaded before the final ownership cleanup and preserved in the branch.
- The current router and `xtask` validate all seven skills. Implementation and PR
  follow-through procedures explicitly compose architecture, verification, and
  applicable UI review gates.
- `docs/architecture.md` now records the implemented presentation evidence without
  weakening the separate browser, platform, Matrix, or update acceptance rules.
- The remote criteria for #2, #4, #10, and #36 were inspected. #36 contains the
  completed slice evidence, and #4 links it once; #2 and #10 were not reduced or
  marked complete.

## Exact next action

1. The product owner reviews and decides whether to merge workflow draft #35.
2. Review the rendered direction and six explicit product questions in
   `docs/design/ui-direction.md`, then review stacked draft #37. Record feedback in
   the direction and shared owners rather than patching one screen.
3. Keep #37 stacked until its base is accepted, then rebase or retarget it as
   needed and repeat affected CI/review gates. The product owner alone decides
   merge; do not enable auto-merge.
4. After the required workflow base is merged, select the next focused, unblocked
   foundation slice under #2/#4 using `$matrix-plan-work` and `$matrix-full-stop`.
   Preserve the runtime, Matrix, updater, and platform acceptance still pending.

## Validation of this handoff

Repository state, issues #2/#4/#10/#36, drafts #35/#37, local checks, application
windows, screenshots, and CI run 46909289534 were inspected directly. Compilation
and screenshots are not represented as browser, cross-platform, accessibility,
Matrix, or full interaction verification.
