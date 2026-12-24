---
id: T1198
title: Open a file after a delayed check without taking focus from a later press
status: in-progress
owner: t1191-launch-token
area: kit
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T1191
---

## Goal

Files T1195 has a small example. A person asks to open a displayed picture. Files waits for the file identity to match, then calls openFile. If the person types in another Files window in between, T1191 takes that later key as the request to open the picture.

The existing row invocation also waits for layout so that it cannot open an obsolete row. Ordinary layouts beat the next marker in the trial. A deliberately delayed commit did not. The Quick Look Open control is still a design question in T650.

Agree on a public way to open a checked document without taking focus from an unrelated later action. Keep the normal direct calls simple. T1195 has the recording boundary and reproduction.

## Done when

- [ ] Show how Files should retain the initiating action or forgo foreground activation after the wait. Verify the documented behavior with a later key in the same app, a change of window and a normal immediate request.
- [ ] Tell Apps what it can use for Open and Open With. Leave file identity checks and the choice of Quick Look controls in Files.

## Log

- 2026-12-24T04:08Z assigned: t1191-launch-token
- 2026-12-24T05:02Z Ten lines of design sent to the Kit coordinator (not started). Checked in activation.rs: a token asked for an older press opens nothing, so a kept press behaves as wanted without new compositor or renderer work.
- 2026-12-24T05:06Z started
