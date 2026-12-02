# Workspace UI direction

Status: initial 0.1.0 direction for product feedback. This document governs the
baseline interface now; 0.4.0 adds user customization without postponing product
quality until then.

## Concrete references

Use the following Slack surfaces as behavioral references, not as assets to copy:

1. [Slack quick-start interface](https://slack.com/help/articles/360059928654-How-to-use-Slack--your-quick-start-guide%20Live): the numbered channel example
   makes the hierarchy concrete—global/sidebar navigation, a channel header,
   messages, reactions, and a composer remain visually distinct while sharing one
   dense work surface.
2. [Slack sidebar anatomy](https://slack.com/help/articles/212596808-Adjust-your-sidebar-preferences): workspace switching, primary navigation, and
   conversation sections are separate layers. Channels and direct messages stay
   scannable, sectioned, and visibly unread rather than becoming large cards.
3. [Slack simplified layout](https://slack.com/help/articles/41214514885907-Use-simplified-layout-mode-in-Slack): at constrained widths, show one primary
   section at a time with an orienting top bar instead of compressing every desktop
   column. This is also the accessibility reference for reducing simultaneous UI.
4. [Slack message composer](https://slack.com/help/articles/202288908-Format-your-messages-in-Slack): the composer is a real multiline text control with
   formatting/actions, visible focus, and predictable Enter versus Shift+Enter
   behavior—not a decorative footer.
5. [Slack thread behavior](https://slack.com/help/articles/115000769927-Use-threads-to-organise-discussions-Use-threads-to-organize-discussions-): a thread
   keeps the parent message in context and moves the detailed discussion out of the
   main timeline. Desktop may use a side panel; narrow layouts replace the main
   content rather than crushing it.

We borrow the information architecture, compact rhythm, and discoverable states.
We do not copy Slack trademarks, illustrations, exact colors, or every product tab.

## Current representative evidence

These images were captured from the running macOS GPUI application with synthetic
content on 2026-12-02. They show rendered appearance, not proof of every interaction:

- [Desktop workspace, 1180 × 832](screenshots/workspace-desktop.png)
- [Narrow workspace, 620 × 812](screenshots/workspace-narrow.png)
- [Component gallery, 1040 × 852](screenshots/component-gallery.png)

## First-screen product character

- The workspace should feel inhabited and work-oriented: realistic names, message
  lengths, unread indicators, activity timestamps, reactions, and a purposeful
  channel topic. Synthetic examples are clearly isolated from production data.
- Deep aubergine navigation gives the product a strong workspace boundary. The
  active conversation uses a brighter blue-violet selection and the content canvas
  stays neutral for sustained reading.
- Borders and surface changes describe hierarchy. Shadows are reserved for floating
  UI; permanent columns should not look like disconnected cards.
- Information is compact but not cramped. The baseline uses comfortable message
  spacing; future density preferences belong to #23.

## Layout

### Desktop, 960 px and wider

The representative shell uses three horizontal layers:

1. A 64 px workspace rail for identity and primary destinations.
2. A 248 px conversation sidebar with workspace controls, search affordance,
   section headings, channels, direct messages, unread badges, and presence.
3. A flexible conversation pane with a 68 px header, bounded scrolling timeline,
   and composer inset at the bottom.

An open thread will add a 360–400 px right panel only when enough width remains.
The main timeline retains a useful minimum width. The first screen does not pretend
that the production thread panel from #11 is already implemented.

### Narrow, below 760 px

Show one primary task at a time. For the first slice, the conversation fills the
window and the header gains a workspace/navigation affordance. Persistent rails and
sidebars disappear rather than shrinking below readable widths. Opening navigation
or a thread later replaces the content with a focused view and an explicit way back.
No horizontal scrolling is allowed for the primary shell.

Between 760 and 959 px, keep the conversation sidebar but omit the workspace rail.
Controls inside the remaining conversation pane wrap according to their own
available width; they must not compress explanatory status text into an unreadable
column merely because the global layout is not yet narrow. These breakpoints are
design tokens and may change after runtime feedback.

## Navigation and density

- Keep global destinations, conversation sections, and conversation rows visually
  distinct. Do not mix settings or workspace switching into the channel list.
- Channel and DM rows target 32–36 px height. Selected, hovered, unread, muted, and
  keyboard-focused rows must be distinguishable. Unread text is stronger and badges
  include a count; selection is not communicated by text color alone.
- Use section headings to support scanning, with quiet casing and spacing rather
  than oversized labels. Collapse controls need an accessible name and focus state.
- The active conversation title and topic remain visible while the timeline scrolls.
  Header actions group on the right and collapse before the title truncates badly.

## Typography and spacing

- Native builds use the platform UI sans-serif through GPUI Kit. The browser shell
  registers Ubuntu for Latin UI text, Hack for monospace text, and the shared Noto
  Sans CJK collection as its CJK fallback. Keep provenance, license, checksum, and
  measured payload impact beside the asset; do not add per-screen font copies or
  overrides.
- Base body text: 15 px with roughly 21 px line height. Sender names: 14–15 px
  semibold. Metadata: 12 px. Section labels: 11–12 px semibold. Conversation title:
  17–18 px semibold.
- Use a 4 px spacing grid. Common gaps are 4, 8, 12, 16, 20, and 24 px. Message
  blocks use 16–20 px horizontal padding on narrow screens and 24 px on desktop.
- Keep readable line length by capping message content near 760 px within very wide
  timelines, while allowing attachments and code blocks their own bounded widths.

## Recurring components

### Message

- Consecutive messages from one sender may group within a short time window; the
  first shows avatar, name, and timestamp. The initial screen keeps all headers
  visible until grouping rules are backed by real event metadata.
- Hover reveals actions without shifting content. Keyboard focus exposes the same
  actions. Reactions and thread reply summaries occupy a stable row below content.
- Pending, failed, edited, redacted, encrypted-unavailable, and unread-boundary
  treatments are explicit states owned by the message/timeline components.
- Text must remain selectable. Variable-height and large-timeline behavior remains
  owned by #2/#7 and must not regress when styling changes.

### Composer

- Use GPUI Kit's real multiline text control so native selection, Unicode, emoji,
  keyboard focus, and IME behavior have one owner.
- The visible frame includes a placeholder naming the destination, a compact action
  row, formatting affordance, and send affordance. Empty and disabled/offline states
  remain understandable without relying solely on color.
- Default intent: Enter sends and Shift+Enter inserts a newline, subject to explicit
  user preference later. The initial design slice does not claim send behavior is
  implemented until #2/#7 verify it.
- Drafts belong to application state per conversation; synthetic gallery state is
  never a production fallback.

### Sidebar

- Separate channels and direct messages. DMs show avatar/presence; channels use a
  hash or appropriate room-type symbol. Private/encrypted status gets an explicit
  icon when implemented.
- Channel rows use the shared GPUI button behavior: Tab and Shift+Tab traverse in
  display order, Enter and Space activate, and keyboard focus uses the 2 px shared
  focus color without changing row geometry.
- Selection, unread count, mention priority, muted appearance, and hover/focus are
  shared row variants, not per-screen color copies.
- The sidebar can eventually resize under #23, but 248 px is the coherent baseline.

### Thread panel

- Desktop: open alongside the conversation only when the main pane remains usable;
  retain the parent message at the top and use a dedicated reply composer.
- Narrow: replace the conversation body and provide an explicit back target.
- Closing restores focus to the originating message. Unread and notification state
  are preserved. Production behavior is scoped to #11.

## State matrix

| State | Required presentation and behavior |
| --- | --- |
| Loading | Preserve shell geometry; use a concise progress label or skeleton that does not impersonate real messages. |
| Empty | Explain why the conversation is empty and offer the next valid action; do not show a blank white pane. |
| Offline/reconnecting | Persistent non-modal banner above the timeline; drafts remain editable when safe and send state is explicit. |
| Error | Plain-language summary, scoped recovery action, and retained context; destructive reset is never the default. |
| Unread | Stronger row label/count plus a timeline divider and restored last-read position; color is supplementary. |
| Hover | Reveal local affordances without reflow. Hover-only actions must also be keyboard reachable. |
| Focus | A 2 px high-contrast ring or inset outline around the focused control; never remove focus without replacement. |
| Disabled | Reduced emphasis plus an explanation where the reason is not obvious; no pointer affordance. |
| Pending/failed send | Message-local status with retry/cancel behavior; failure must not look delivered. |
| Permission/recovery | Explain the missing capability or encryption state and route to a safe next action without claiming data can be recovered. |

## Shared design-system ownership

- `crates/app/src/design/tokens.rs` owns the baseline palette, type sizes, spacing,
  dimensions, radii, borders, breakpoints, and interaction colors.
- `crates/app/src/design/components/` owns recurring workspace presentation. Screens
  compose those pieces and keep only screen-specific orchestration.
- The development gallery is launched from the same application with `--gallery`.
  It exercises real tokens/components and representative states; it is not a second
  design system or production route.
- Product feedback changes this document and the shared owner first, followed by
  affected callers. Screens must not locally override an agreed correction.

## Acceptance for every UI change

- Define affected desktop/narrow layouts and visual/interaction states.
- Reuse existing tokens/components or explain a concrete new abstraction.
- Verify keyboard order, visible focus, scrolling, and responsive behavior relevant
  to the change. Exercise the actual interface where tooling permits.
- Include representative synthetic-data screenshots in the PR when possible and
  state the exact viewport/platform. A screenshot does not prove interaction.
- Compare with these references and existing screens; fix inconsistency introduced
  by the change. Track larger evidenced gaps in the owning GitHub issue/milestone.

## Product decisions needing feedback

The first representative screen uses the defaults in **bold** so feedback can be
specific:

1. Navigation character: **deep aubergine rail/sidebar with blue-violet active
   rows**, or a more neutral graphite navigation surface?
2. Message density: **comfortable 12–16 px vertical rhythm**, or Slack's more compact
   scanning density as the fixed baseline before preferences exist?
3. Narrow navigation: **single-task drill-in with an explicit back/navigation
   affordance**, or an overlay drawer that preserves the conversation underneath?
4. Workspace rail: **separate 64 px global rail on wide desktop**, or fold workspace
   identity into the conversation sidebar until multiple accounts/workspaces exist?
5. Threads: **right-side panel on wide desktop and replacement view on narrow**, or
   a separate window/surface as the primary desktop behavior?
6. Message grouping: **show sender metadata on every synthetic message for clarity
   now**, or group consecutive messages immediately before real event metadata lands?

Record answers here and update tokens/components in the same change so subsequent
screens inherit the decision.
