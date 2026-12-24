---
id: T1340
title: Store — Share a pending app action across detail windows
status: in-progress
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:29Z
parent: T851
---

## Goal

T1332 found two Update calls for the same app when separate detail windows shared a jobs subscription. Check the same case for Install, Remove and a delayed Cancel. Keep each window’s selection and offer independent.

Try the smallest way of keeping one action per app for this Store session, even before a reply and if the initiating window closes. A second app must remain usable. Preserve the existing checks for the current build, branch, source and installation. Keep Update All, other processes and the design separate.

## Done when

- [ ] Reproduce and measure the overlap with independent detail readers. Compare the request count and inventory reads before and after, including navigation, a lost reply, a changed selection and the last reader leaving.
- [ ] Exercise generated calls and strict types. Verify one followed Watch, cancellation of the exact acknowledged job only and no automatic second write. Show how to keep pending work through a window closing.
- [ ] Review the change and verify the combined Linux runs and the code on main.

## Log

- 2026-12-24T08:29Z started
