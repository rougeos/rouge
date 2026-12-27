---
id: T2053
title: Files — Keep the Save draft when an external disk leaves
status: in-progress
owner: apps-disk-chooser
area: apps
created: 2026-12-27
updated: 2026-12-27T12:46Z
parent: T2031
---

## Goal

A person has typed a filename in Save when the disk disappears. Keep the draft available without silently saving to Home or another disk.

Try this with the current Files request controller and generated data. Cover a pending replacement confirmation and return of a volume with the same name. Keep the T659 design round separate.

## Done when

- [ ] Show whether the draft survives, the earlier confirmation ends, and Home stays available. Cover cancellation and a late answer during removal.
- [ ] Distinguish a read-only destination from an unavailable one. Require an explicit new choice before confirming. Record which parts need Kit and a real portal.

## Log

- 2026-12-27T12:46Z started: Trying a generated Save request across drive removal, including unfinished typing, a delayed Replace answer and an explicit new destination.
