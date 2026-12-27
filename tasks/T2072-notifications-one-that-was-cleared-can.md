---
id: T2072
title: Notifications: one that was cleared can be found for a little longer
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T13:32Z
parent: T1599
---

## Goal

A notification that was cleared can still be found for a little longer, in case it was cleared by mistake or too soon.

The owner, 2026-12-27, on T1599: "Also, we should keep an archive of dismissed notifications, like on Android, so they can still be found for a little longer (unless removed by the app of course)."

What is settled by it:
- A notification that its own app takes back is gone from both places at once.
- One that nobody clears goes by itself after a week (D256).

To be drawn and asked, in one round with a preview:
- Where they are found: from the column that the clock opens, without making it busier.
- How long they stay. Android keeps a day.
- Whether one that was pressed is found there too, and one that went after its week.
- Whether one can be removed for good, one by one or all.

They stay in the desktop's own file, on this computer only, as the others do. The limits (50 an app, 500 in all) need a word for the archive, so that one app cannot push out the rest.

## Done when

- [ ] The owner has seen in a preview where cleared notifications are found and how long they stay, and said it is right
- [ ] A cleared notification is found again for that time, and is then gone from the disk
- [ ] One that its app takes back, or whose app is removed, is in neither place, at once
- [ ] Never in a backup or the history, never on the locked screen, never in a log line
