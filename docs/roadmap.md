# Roadmap index

GitHub Milestones and Issues are the sole planning source of truth. This document
explains the release boundaries and links to the planning records; it does not
duplicate issue status or acceptance criteria. No milestone title claims support
until its issues are verified, merged, and released with product-owner approval.

| Milestone | Outcome boundary |
| --- | --- |
| [0.1.0](https://github.com/mijelsma/matrix-workspace-client/milestone/1) | secure everyday messaging on macOS, Windows, Linux, and web: shell, authentication/profile, encryption/recovery, messaging, Spaces/rooms, offline reliability/notifications, distributable builds, basic light/dark/system themes, and a working user-initiated install/restart update experience |
| [0.2.0](https://github.com/mijelsma/matrix-workspace-client/milestone/2) | richer chat and organization: threads, search/navigation, multiple accounts, key import/export, administration/moderation, notification controls, expressive content, organization, presence, and verified PWA support |
| [0.3.0](https://github.com/mijelsma/matrix-workspace-client/milestone/3) | interoperable audio/video calling and separately scoped screen sharing, with platform/media infrastructure proven first |
| [0.4.0](https://github.com/mijelsma/matrix-workspace-client/milestone/4) | extended themes/accent colors, typography/density/layout, workspace appearance, persisted customization, optional effects/reduced motion, and refined notification presentation; basic themes belong to 0.1.0 |

## Traceability

These links are the recorded planning index; check current remote state and exact
acceptance coverage before execution. They do not prove features are implemented
or independently verified.

- 0.1.0: [foundation validation #2](https://github.com/mijelsma/matrix-workspace-client/issues/2), [agent workflow #3](https://github.com/mijelsma/matrix-workspace-client/issues/3), [desktop/web #4](https://github.com/mijelsma/matrix-workspace-client/issues/4), [workspace UI foundation #36](https://github.com/mijelsma/matrix-workspace-client/issues/36), [authentication/profile #5](https://github.com/mijelsma/matrix-workspace-client/issues/5), [encryption recovery #6](https://github.com/mijelsma/matrix-workspace-client/issues/6), [messaging/files #7](https://github.com/mijelsma/matrix-workspace-client/issues/7), [rooms/DMs/Spaces #8](https://github.com/mijelsma/matrix-workspace-client/issues/8), [offline/notifications #9](https://github.com/mijelsma/matrix-workspace-client/issues/9), and [packaging/updates #10](https://github.com/mijelsma/matrix-workspace-client/issues/10).
- 0.2.0: [threads #11](https://github.com/mijelsma/matrix-workspace-client/issues/11), [search/quick navigation #12](https://github.com/mijelsma/matrix-workspace-client/issues/12), [multiple accounts #13](https://github.com/mijelsma/matrix-workspace-client/issues/13), [key import/export #14](https://github.com/mijelsma/matrix-workspace-client/issues/14), [room/Space management #15](https://github.com/mijelsma/matrix-workspace-client/issues/15), [notification controls #16](https://github.com/mijelsma/matrix-workspace-client/issues/16), [stickers/GIFs/custom emoji #17](https://github.com/mijelsma/matrix-workspace-client/issues/17), [saved and organized work #18](https://github.com/mijelsma/matrix-workspace-client/issues/18), [presence/status #19](https://github.com/mijelsma/matrix-workspace-client/issues/19), and [PWA #20](https://github.com/mijelsma/matrix-workspace-client/issues/20).
- 0.3.0: [audio/video calls #21](https://github.com/mijelsma/matrix-workspace-client/issues/21) and [screen/window sharing #22](https://github.com/mijelsma/matrix-workspace-client/issues/22).
- 0.4.0: [themes/typography/layout #23](https://github.com/mijelsma/matrix-workspace-client/issues/23), [workspace appearance #24](https://github.com/mijelsma/matrix-workspace-client/issues/24), [optional effects #25](https://github.com/mijelsma/matrix-workspace-client/issues/25), and [notification presentation #26](https://github.com/mijelsma/matrix-workspace-client/issues/26).

Milestone 0.5.0 and [incoming-webhook issue #27](https://github.com/mijelsma/matrix-workspace-client/issues/27)
were retired after product-scope review: an always-on Slack-compatible receiver is
a separate server-side Matrix bridge or integration gateway, not a responsibility
of this desktop/web client. The closed records remain available as history.

Unscheduled backlog issues have no milestone: [native iOS/Android #28](https://github.com/mijelsma/matrix-workspace-client/issues/28), [polls #29](https://github.com/mijelsma/matrix-workspace-client/issues/29), [voice messages #30](https://github.com/mijelsma/matrix-workspace-client/issues/30), [media/file gallery #31](https://github.com/mijelsma/matrix-workspace-client/issues/31), [message links/deep links #32](https://github.com/mijelsma/matrix-workspace-client/issues/32), [optional direct GitLab profile sync #33](https://github.com/mijelsma/matrix-workspace-client/issues/33), and [persistent drop-in calls #34](https://github.com/mijelsma/matrix-workspace-client/issues/34). Native mobile has no invented release commitment.

Use the [GitHub issue list](https://github.com/mijelsma/matrix-workspace-client/issues)
for the exact feature coverage, dependencies, acceptance criteria, priority, and
current state. Use `$matrix-plan-work` before changing roadmap scope.

## Execution and acceptance rules

- Treat broad feature issues as parents. Before execution, create focused child
  issues where needed, identify dependencies, and preserve complete acceptance
  coverage. Do not duplicate existing work or close a parent after only one child.
- Use demonstrable vertical slices: a coherent user outcome or a resolved
  technical uncertainty, not empty layers, placeholder services, or docs alone.
- The Slack-inspired UI belongs to 0.1.0. Use the shared design direction and UI
  components throughout implementation. Customization in 0.4.0 does not postpone
  baseline visual coherence or usable interactions.
- Foundation issues #2 and #4 must distinguish native/WASM compilation from
  desktop/browser execution and Matrix integration. A WASM library build alone
  does not satisfy the requirement for a runnable web client.
- Issue #10 must cover the agreed working update flow: availability checks,
  stable/preview channels, user-initiated installation/restart, artifact
  verification where applicable, and data/session preservation. Packaging or CI
  foundations alone are insufficient. Document target-specific delivery and web
  reload behavior honestly.
- Keep implementation, automated checks, actual runtime evidence, review,
  merging, and release approval distinct. Missing access, keys, signing material,
  runtime platforms, or server facilities becomes an explicit blocker or issue;
  it does not silently reduce the agreed release scope.
- New ideas and unrelated technical debt belong in GitHub issues. Unscheduled
  work stays without a milestone until a release decision is made.
