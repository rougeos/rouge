---
id: T2020
title: Preview — Keep two opened pictures in their own windows
status: queued
owner: Preview launch agent
area: apps
created: 2026-12-27
updated: 2026-12-27T09:46Z
parent: T1417
---

## Goal

D542 settles how to open a different document. Extend the private T1417 trial to accept two image requests and keep each document open when the other closes.

Use generated paths and a controlled host. Leave the live design, installation, grants and restoration unchanged. Keep any unresolved behavior separate from the two-document case.

## Done when

- [ ] Exercise two distinct single-image opens through the candidate entry in both close orders. Confirm the path, identity and lifetime of each viewer, including a fresh open after a close.
- [ ] Independently check how each viewer gets its display scale, commands and close event. Demonstrate what the controlled host can check and record what needs a real desktop.
- [ ] Replay the candidate with the reviewed reader, check the limits and record the next step for delivery.
