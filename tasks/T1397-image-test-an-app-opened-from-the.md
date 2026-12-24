---
id: T1397
title: Image test: an app opened from the launcher has the keyboard at once
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T10:32Z
parent: T1284
---

## Goal

In the image's test an installed app opened from the launcher does not get the keyboard, because our small test client ignores the token the launcher hands it. Real apps (GTK, Qt, browsers) use theirs.

Kit asks to see that way hold in the image: with the token used, the app's window has the keyboard at once.

## Done when

- [ ] The test client presents XDG_ACTIVATION_TOKEN with its first window (xdg_activation_v1)
- [ ] G7 judges that the opened app's window has the keyboard at once, and, for a start without the token, that the window before has it back after about 6 s
