---
id: T1581
title: Lists: what our own part of a new row costs in a fast scroll
status: in-progress
owner: t1581-row-cost
area: kit
created: 2026-12-26
updated: 2026-12-26T07:11Z
parent: T1566
---

## Goal

In a very large window a fast scroll through a list still has frames that take longer than the 4 ms an app has at 120 pictures a second. Other scenes no longer do, but for the first frames after a start.

The frames that take long are those that bring in new rows. Most of that work is the renderer's, and its new version in January changes just that part, so it is not touched before.

But a part of it is ours. When the renderer asks for a row, our code turns the row's record or React's elements into what the renderer draws. Nobody has measured how much of a slow frame that is.

This task measures it, and cuts what is worth cutting on our side.

The bench that shows it has two faults of its own, which are repaired here:

- the first frames after a start are counted as if they were ordinary ones;
- a window that grows is measured against its first size.

## Done when

- [ ] What our own part of a frame with new rows costs is counted, for both kinds of list, beside the renderer's: building a row, applying a batch, and waiting
- [ ] Each cut that is made is shown by rounds of old and new by turns on one runner, and the rows look the same to the byte
- [ ] The bench leaves out a start's first frames or tells them apart, and counts a window that grows by its own size
- [ ] `kit/docs/proposals/app-frame-cost.md` says what was found, and what is left for the renderer's move in January

## Log

- 2026-12-26T05:29Z assigned: t1581-row-cost
- 2026-12-26T05:31Z started
- 2026-12-26T05:31Z Plan sent to kit-coordinator, waiting for its answer before code. Read so far: a changed virtual_rows_version makes the renderer (at our pin) ask a list for row keys again, and a React list passes the node's own version. A suspect, not measured.
- 2026-12-26T05:33Z Job gh-51903542969: counts of row keys and rows asked a frame, both lists, 5120x2880, hosted runner (commit d158eb9fe).
- 2026-12-26T05:52Z First count (hosted runner, no graphics card, 5120x2880, job gh-51904555962). React list: all 58 frames over 4 ms asked for 10,002 row keys each; no frame without a key request went over 2.73 ms. Template list: no key asked, no frame over 4 ms. Why keys are asked: the list's version moves with any change below it, and a row's key changes when it is mounted. Next: the times, to know our share.
- 2026-12-26T05:53Z In plain words: the React list (VirtualList) makes the renderer ask for the name of every one of its 10,000 rows again at each batch that brings rows in, and those are the slow frames. No app we ship uses this list today. Next: time our own part of it, then a design for not asking when only the mounted rows change (coordinator's word).
- 2026-12-26T05:59Z Coordinator agreed the keys design (and that focus and selection end as on main). Built: kit-core row_keys.rs, commit 42b9e96c0, unit tests with two planted faults running (gh-51906187293).
- 2026-12-26T06:12Z Unit tests of the row keys: 4 pass, both planted faults seen red (gh-51906187293). Running: old against new pictures and list checks (gh-51907315074); timers, planted costs and overhead (gh-51907560834); ten rounds old against new (gh-51907570213).
- 2026-12-26T06:25Z Old against new: 21 of 24 steps the same; a new row height used heights measured before (first visible row 86, not 100). Found by the comparison, repaired in 1b920f17c (rows not mounted are renamed at a new height). The list checks (lists, tall-list, list-ends, list-top) had no failures. Rerunning both.
- 2026-12-26T06:37Z Rows' keys, hosted runner, 10,000 rows at 5120x2880, ten rounds by turns (gh-51907570213): React list frames over 4 ms 250 of 1745 to 17 of 1743, slowest hundredth 5.62 to 3.99 ms; template list unchanged. Unit tests 5 pass, three planted faults seen red (gh-51908924994); lint clean. The sampled key timer over-reads under planted costs (gh-51907560834), so its figure is not used.
- 2026-12-26T06:42Z Changed after the coordinator's read: only a list drawn elsewhere (further window, shell surface, popup) gives up every row's key; the timers are removed; the inspect 'lists' answer counts row keys asked for and tall-list checks a flick asks for none. A hosted job checks it (gh-51910785165), and looks into one far-scroll difference left after the row height changed (150000 old, 149940 new).
- 2026-12-26T07:11Z Checked on a hosted runner (gh-51911132065): the row keys' unit tests 5 of 5 and the three planted faults each seen fail; lint clean; lists, tall-list, list-ends and list-top 0 failures, also with overlays in surfaces of their own; a planted fault that renames keys on each batch fails tall-list's new key check. Old against new pictures: 23 of 24 the same. The far scroll after a row height change differs on purpose: the old build moved the rows on screen by 60 px one batch after landing, the new one holds them. Timing round now.
