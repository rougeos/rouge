---
id: T1149
title: Files — Keep Quick Look on the selected file when rows change order
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:35Z
parent: T650
---

## Goal

A picture may still be loading when a folder changes order or the selected row scrolls out of view. Follow the existing Files controller with generated entries, including different file keys whose labels look alike.

Check what happens when a change affects the selected file itself. Separate that from a change that only reorders rows. Keep this independent of the pending designs in T650 and T1133.

## Done when

- [ ] Compare a sort during loading with a sort after the picture appears. Record file opens, cancellations and the item shown.
- [ ] Include a new selection, a refreshed listing, a late picture and a row that leaves the visible set. Record a repeatable case for any wrong result.

## Log

- 2026-12-24T01:24Z started
- 2026-12-24T01:24Z Following the current controller with generated rows and delayed reads. T1030 covered scrolling. This pass checks whether reordering the same rows restarts the selected picture or admits a late one.
- 2026-12-24T01:24Z Tracing exact-key rows through the Files and Kit readers. Comparing a plain sort, viewport changes and a replacement with and without a named watch event.
- 2026-12-24T01:27Z Prepared a Linux run with generated JPEGs, real file opens and a held reply after decoding. The first bounded wait for a shared guest slot expired after 28 seconds before extraction. Checking availability before retrying.
- 2026-12-24T01:29Z All three guest slots stayed busy for over a minute. The replay now checks for a free slot before taking the drawing lock. Added cases for giving the selected thumbnail back to an offscreen row and a refresh without a watch.
- 2026-12-24T01:33Z All three local Linux slots have been occupied for more than three minutes, including a lock process observed for over 90 minutes. Asked OS whether this is expected. The current bounded replay waits without holding the Mac drawing lock. T1153 is proceeding separately.
- 2026-12-24T01:33Z A six-minute bounded wait now uses the normal Linux lock alone. The rest of the Mac remains available. OS reports releasing an idle guest.
- 2026-12-24T01:35Z OS confirmed an idle virtual machine held a slot for 94 minutes. The machine stopped and another job acquired that slot before our next five-second check. Continuing the bounded wait without holding the drawing lock.
