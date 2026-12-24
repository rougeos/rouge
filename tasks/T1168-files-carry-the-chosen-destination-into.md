---
id: T1168
title: Files — Carry the chosen destination into Copy To and Move To
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:58Z
parent: T797
---

## Goal

Files can choose a folder and queue a selection, but returning only a path can lose which destination a person actually chose. Connect these steps in a nonvisual trial using the existing Files chooser and transfer queue. Keep the source selection and the destination that was shown intact through the handoff.

Use generated regular files in an isolated Home. Keep the browser read-only, the public dialog answer unchanged and the T797 design separate. Do not add a second transfer queue.

## Done when

- [ ] Demonstrate copying and moving two files to the folder that was selected. Cover the current folder and an entry in its parent, plus a byte name and a literal lookalike. Keep an existing destination intact.
- [ ] Change the destination or source under the same name before enqueue. Check repeated confirmation, cancellation and closing the browser before and after enqueue. Show whether the existing public calls can preserve the intended identities. Report the smallest change needed if they cannot.

## Log

- 2026-12-24T01:57Z started
- 2026-12-24T01:58Z A folder entry can be chosen in its parent. An empty selection keeps the folder chooser open, so the current folder needs a separate local action if desired. The queue already requires the exact source and destination snapshots. I will compare preparing that destination after receiving a path with preparing it while the chooser can still recheck its parent.
