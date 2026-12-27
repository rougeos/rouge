---
id: T1965
title: Software — Check what a fresh session knows about a completed install
status: in-progress
owner: Software installation agent
area: apps
created: 2026-12-27
updated: 2026-12-27T05:40Z
parent: T508
---

## Goal

T1777 compared the source after Install within the same session. Check which evidence survives when the last window closes before the service reports completion. Compare with leaving one window open.

Exercise the current controllers with generated replies. Keep the service contract in T1773 and leave live installs alone.

## Done when

- [ ] Observe the same and changed source across a restart with a retained and a missing job. Track an intervening reinstall and a missing installation identity. Separate the job outcome from proof of the reviewed source.
- [ ] Count writes and check cancellation rights after reopening. Identify the minimum evidence a future caller would need and what it cannot infer. Keep the replay and any experimental change private.

## Log

- 2026-12-27T05:40Z started: Comparing a fresh session with one window left open when the install finishes. Using generated job and inventory replies.
