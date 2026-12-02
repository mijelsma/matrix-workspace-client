---
name: matrix-ui
description: Implement and review the Matrix Workspace Client interface as a coherent Slack-inspired GPUI product. Use for workspace layouts, navigation, messages, composers, thread panels, design tokens, reusable UI components, interaction states, responsiveness, accessibility, component previews, screenshots, or visual acceptance review.
---

# Build and review the workspace UI

Treat product design as part of 0.1.0 acceptance, not later polish. Preserve useful
screens while moving shared decisions into one design system.

## Establish context

1. Read `docs/design/ui-direction.md`, the owning issue, affected screens, and the
   relevant official references linked by the direction.
2. Run the existing interface before changing it when the environment permits.
3. Search presentation code for an existing token, component, state treatment, or
   interaction owner. Extend or refactor it instead of creating a near-copy.
4. State the visual and interaction acceptance criteria for desktop and narrow
   layouts. Keep unresolved product choices visible rather than guessing silently.

## Implement coherently

- Use GPUI Kit as the selected component family. Add another dependency only for a
  demonstrated gap and document why the existing family cannot own it.
- Put colors, typography, spacing, dimensions, borders, and interaction-state
  values in shared tokens. Screens compose tokens; they do not redefine palettes.
- Give recurring patterns one reusable component. Preserve separate components
  where behavior genuinely differs; avoid option-heavy universal widgets.
- Keep synthetic preview data under an explicit demo boundary. It must not be a
  production fallback, reach Matrix adapters, or contain real user content.
- Maintain clear focus order, visible focus, keyboard operation, bounded scrolling,
  readable contrast, and a narrow layout that preserves the primary task.
- Model loading, empty, offline/reconnecting, error, unread, hover, pressed,
  disabled, and focused states deliberately. Do not rely on color alone for status.
- Record product feedback in the direction and shared owner so later screens inherit
  it. Do not patch one screen around a shared design correction.

## Review with real evidence

1. Run focused headless UI tests for rendering, focus, keyboard, and layout behavior
   that the test harness can observe.
2. Run the actual interface at representative desktop and narrow sizes. Inspect
   hierarchy, density, clipping, scrolling, focus, hover, and the relevant states.
3. Capture representative app-window screenshots when safe and possible. Use only
   synthetic content; never expose tokens or real decrypted messages.
4. Compare the result against the direction, the concrete references, and affected
   existing screens. Fix inconsistencies introduced by the change.
5. Say exactly what was visually inspected. A build or headless render alone is not
   visual verification, and a screenshot alone does not prove interaction.
6. Route larger, evidenced gaps through `$matrix-plan-work`; perform small relevant
   cleanup in the current change.

## Pull-request evidence

Include the relevant desktop/narrow screenshots when possible, acceptance criteria
actually exercised, reused tokens/components, any new abstraction or dependency and
why, obsolete styling/components removed, and remaining design debt linked to a
concrete issue. Keep unverified keyboard, IME, accessibility, browser, or platform
behavior explicit.
