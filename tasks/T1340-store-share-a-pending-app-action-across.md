---
id: T1340
title: Store — Share a pending app action across detail windows
status: in-progress
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:36Z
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
- 2026-12-24T08:30Z Reproduced before edits on 14cb7e2b9. With one followed Watch, two independent windows sent two requests each for Install, Update, Remove and Cancel. Closing the initiator before receipt aborted the write and re-enabled the other window.
  - Both detail and group actions recovered from a lost reply with a fresh empty Watch. Scripted busy evidence followed by 61 identical empty heartbeats kept both pending. This does not establish a real retention failure.
- 2026-12-24T08:34Z The Store session now keeps requests by app alongside its shared Watch. With two independent inventories, each action and the delayed Cancel sent once. Both windows made a fresh List at completion. The remaining window retained the request and received its acknowledgement after the initiating window closed.
  - A lost reply took one fresh Watch across the two windows and then two independent local reads. All 108 previous Store checks, strict types and structure passed in the initial replay. Adding permanent multi-window coverage.
- 2026-12-24T08:36Z T1341 will check the separate unchanged Watch case against the OS ten-minute retention interval. Keep the shared session work here.
