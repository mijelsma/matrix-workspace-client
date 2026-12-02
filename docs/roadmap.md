# Delivery roadmap

Each milestone should be delivered through focused issues and reviewable pull requests. The order may change after product review, but dependencies should not be skipped.

## 0. Native foundation

- Native GPUI application and workspace shell
- GPUI Kit dependency compatibility verified by the build
- Virtualized demonstration timeline
- Core/UI boundary, tests, CI, and contribution rules

## 1. Matrix session and cached startup

- Matrix adapter crate using matrix-rust-sdk
- Generic homeserver entry with no server prefilled
- Password and server-advertised SSO login
- Secure session restoration
- SDK SQLite state and crypto stores
- Cached room list and recent messages rendered before network sync

## 2. Reliable conversations

- Incremental sync updates and pagination
- Sending with local echo and failure/retry states
- Edits, replies, reactions, redactions, attachments, and read state
- Room creation, joining, leaving, invites, and member views

## 3. Verified encryption experience

- Encrypted receiving and sending across restart
- Device verification and trust states
- Cross-signing and recovery setup/import
- Key backup and actionable undecryptable-event states
- Automated adapter tests plus documented real-homeserver verification

## 4. Workspace completeness

- Search, threads, mentions, unread navigation, notifications, and preferences
- Accessibility, keyboard navigation, theming, and localization foundations
- Performance budgets for startup, scrolling, memory, and large workspaces

## 5. Calls

- MatrixRTC compatibility decision and proof of concept
- One-to-one and room call experience
- Camera, microphone, screen sharing, device selection, and permission handling
- Cross-platform interoperability and failure-state verification

No milestone title is a claim of support until its acceptance criteria have passed.

