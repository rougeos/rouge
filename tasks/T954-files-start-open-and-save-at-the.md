---
id: T954
title: Files — Start Open and Save at the location an app suggests
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:06Z
parent: T659
---

## Goal

Use the T952 trial to prepare the initial folder and Save name in the internal chooser. Keep edits and navigation made while the suggestion is being read. A caller’s hint gives no access and cannot navigate outside Home.

Keep the full destination available from the same state a confirmation will use. The T659 design, grant checks and portal registration remain separate.

## Done when

- [ ] Use the shared folder cache and exact byte keys. Check absent names, a usable file, missing or inaccessible folders, competing hints and a non-text basename. A link cannot lead the request outside the displayed folder.
- [ ] Prove that typing, navigation, cancellation, caller loss and independent requests defeat stale results. Keep the draft when filters change. Require explicit Replace against the unfiltered listing.
- [ ] Review the controller with Kit and run the relevant tests on both Linux targets before landing. No real grant, launch registration or new visual behavior.

## Log

- 2026-12-23T18:05Z started
- 2026-12-23T18:06Z Starting from dec31e54e in a separate worktree. The initial chooser can share the existing folder request checks for Home and links while preserving byte components. Holding a temporary subscription until the first visit allows cancellation or an edit to retire the hint immediately.
