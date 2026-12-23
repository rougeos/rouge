---
id: T1093
title: Files — Isolate the slower first frame on the image
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:53Z
parent: T117
---

## Goal

The 40 alternating starts in the T704 G8 report took a median 197.7 ms on the candidate and 157.2 ms on the older image. The limit is 1.10 times the earlier median. Identify which measured part of launch grew and whether the existing evidence supports a Files change.

Read the app, Kit, and test timing boundaries. Compare Kit T766 and T1061 before attributing time to the renderer or compositor. Keep the first useful listing on the first visible frame.

## Done when

- [ ] Reconstruct the same-run comparison from the saved G8 results. Give the distributions, paired differences and the meaning of each timestamp. Identify what the test cannot measure.
- [ ] Check what changed in the Files startup path and which explanation the measurements support. Give a bounded comparison to isolate the remaining cause, with no image change. Route any dependency and keep image and physical display checks separate.

## Log

- 2026-12-23T22:53Z started
