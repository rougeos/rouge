---
id: T1366
title: Settings and Store — Follow an update preference through closing and reopening Settings
status: done
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:43Z
parent: T1260
---

## Goal

Use both live controllers against one generated service. Close the last Settings reader during SetUpdates, then reopen before the reply. Keep the Store reading throughout.

Try a fast second press and a delayed or lost first answer. Check whether the setting can silently revert or one press can write twice. Use isolated generated inputs only.

## Done when

- [x] Trace confirmed and pending values, submitted calls, job changes, subscribers and cleanup for both apps. Distinguish independent delayed readings from a persistent disagreement or wrong write.
- [x] Compare the traces with the actual service ordering rules. Share a bounded replay and recommend an implementation change only if a reachable case needs it.

## Log

- 2026-12-24T09:37Z started
- 2026-12-24T09:38Z Settings closes its Watch during SetUpdates and aborts the call when its last reader leaves. OS checks for a departed caller while holding the same lock used by Watch and keeps that lock through save and readback. I will separate leaving before and after this check, and delay Store delivery independently.
- 2026-12-24T09:40Z Two mounted readers per app used one generated service through Kit sockets. In seven permitted orders, Settings reopened checking, retired presses did nothing and both apps agreed after delivery. Closing before the caller check prevented the first save. Closing inside the protected write left the new reader waiting for the committed value.
  - An extra diagnostic injected old state on a fresh Watch after a later successful save. It briefly changed Settings until the next snapshot. This ordering requires a service violation or an independent subsequent change.
- 2026-12-24T09:41Z Two complete replays matched. Nine service-order cases used 16 SetUpdates calls and closed all 50 connections. A single press still produced one request after reopening on either side of the caller check. No changes were repeated by the controllers.
  - Store could receive an older captured Off after Settings confirmed On, then caught up on the next reading. In the generated jobs, the automatic group stayed cancelled and the personal download advanced. No controller change indicated. This checks Kit sockets and JS with controlled service timing. No live OS service ran.
- 2026-12-24T09:41Z checked: Trace confirmed and pending values, submitted calls, job changes, subscribers and cleanup for both apps. Distinguish independent delayed readings from a persistent disagreement or wrong write.
- 2026-12-24T09:41Z checked: Compare the traces with the actual service ordering rules. Share a bounded replay and recommend an implementation change only if a reachable case needs it.
- 2026-12-24T09:41Z blocked: Awaiting Apps review of the generated service replay and OS ordering comparison.
- 2026-12-24T09:43Z Reproduced the readings on the Mac and in an isolated Linux arm64 run, with identical traces. Reviewed the service lock around caller presence, saving and readback. A delayed Watch can briefly show the old value in Store. It cannot override the next reading in Settings.
  - The nine permitted schedules and a separate control used a generated service through Kit sockets. Nothing wrote a real setting.
- 2026-12-24T09:43Z done
