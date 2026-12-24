---
id: T1264
title: Store — Start one installation from the current app page
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:56Z
parent: T851
---

## Goal

Connect the first nonvisual Store action to Kit T1254, using the inventory and offer already read for the current app. A double press, a stale page or a lost reply must never install an unintended or additional build. D410 places Install on the app page.
Use generated service replies through Kit only. No real installation, live service, preview edit or new interface. Keep the later update and removal actions separate.

## Done when

- [ ] A fresh matching offer, complete inventory and current job reading allow one Install with the shown source and commit. Check two sources, a stale positive reply with incomplete system inventory, refresh, rapid repeated activation, a different visit to the same page, and changed builds.
- [ ] Reconcile an accepted job, a job reported before the reply, Changed, a refusal and an uncertain response without automatic writes or an implicit network lookup. Exercise the existing Store readers, check types and tests, and report the remaining installed and design dependencies.

## Log

- 2026-12-24T05:52Z started
- 2026-12-24T05:54Z Prepared the Store on 46e65381a with separate local overlays for the Kit job methods at 58dc1475c and the T1261 reader. The current page already validates the offered build and the enabled source. Install also needs a complete system listing and a current Watch reading at the press.
- 2026-12-24T05:56Z The T1261 reader skips duplicate heartbeats. After a lost reply, waiting for a different snapshot could strand an empty queue. OS T516 supports a one-time local Watch read. I will check the newer live reading first and keep uncertain work blocked until local evidence is fresh.
