---
id: T1088
title: Files — Select a new folder during Save and wait for Open
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:38Z
parent: T659
---

## Goal

Use the T1085 trial to let a person create a folder during Save. Stay in the parent and select the visible directory after the listing refreshes. Let the person open it and inspect the destination before saving.

Keep the name and filter. Respect a newer selection, search or visit. Use the existing folder operation and confirmation checks. No new access or automatic cleanup.

## Done when

- [ ] Create a folder from a current Save request. Reject conflicts, stale requests and duplicate submissions. A late reply cannot override newer input, a changed visit or a cancellation.
- [ ] Highlight only a directory visible in the current search. Preserve the draft and filter. Test wrong-name reuse, failed refresh, another dialog and explicit Open followed by a separate checked Save or Replace.
- [ ] Review and test the controller with T1087. Verify both Linux targets before landing with Kit. Design, live input and desktop integration stay in T659.

## Log

- 2026-12-23T22:38Z started
