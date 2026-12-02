# Project development skills

These folders use the [Agent Skills](https://agentskills.io) `SKILL.md` format.
`AGENTS.md` routes work to the smallest applicable skill. Codex environments that
discover `.agents/skills/` can invoke a skill by name (for example,
`$matrix-full-stop`). Otherwise, read the linked `SKILL.md` directly. These are
agent instructions, not application slash commands, background workers, or a
promise that every client auto-loads them.

| Skill | Use it when |
| --- | --- |
| `matrix-plan-work` | discovering, refining, prioritizing, or creating GitHub issues |
| `matrix-issue-to-pr` | claiming an issue and implementing a focused review-ready PR |
| `matrix-architecture` | designing or reviewing boundaries, state, reuse, and codebase health |
| `matrix-ui` | implementing and visually reviewing the shared workspace interface |
| `matrix-verify` | choosing automated checks and recording runtime/platform evidence |
| `matrix-follow-pr` | inspecting and repairing CI or review findings after a push |
| `matrix-full-stop` | composing the workflow through a review-ready PR |

The follow-through and end-to-end operating pattern is adapted from SolidCraft's
skills, which in turn adapt tstack material by Theo Browne. The applicable MIT
notice is preserved in [LICENSE-tstack](LICENSE-tstack). Matrix-specific
architecture, verification, security, and planning rules are original to this
repository.
