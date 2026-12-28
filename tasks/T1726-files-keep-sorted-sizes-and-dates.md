---
id: T1726
title: Files — Keep sorted sizes and dates current while a folder changes
status: done
owner: Files listing agent
area: apps
created: 2026-12-26
updated: 2026-12-27T18:48Z
parent: T1133
---

## Goal

Prepare the shared folder reading List needs for date and size order. Use T1479 to update the affected rows without keeping every detail observation live. Keep the existing visible rows responsive and the work private until the design is settled.

## Done when

- [x] Two readers of one folder share the work. After a single edit, a burst and an edit during the last lookup, both readers withdraw outdated results and agree with a fresh reading. Bound outstanding requests and retries.
- [x] Handle changes with no name, watch loss, replacement, budget exhaustion and either reader leaving. No partial reading appears complete. Show the cost on generated files and leave the preview and stored preferences unchanged.

## Log

- 2026-12-26T17:05Z started: Reviewing the existing Files listing, sort caller and cache invalidation paths. The candidate stays nonvisual and will use generated folder readings only.
- 2026-12-26T17:07Z The current cache already groups detail requests in 24s. A first consumer can borrow that path for a whole reading. The cache must retire the reading when its listing or watch goes away, even if a refresh delivers the same names.
  - The candidate will add a nonvisual List order consumer for size and modified time only. A quiet interval can trigger a correction without resetting the overall retry budget. No existing Name sort or stored choice changes.
- 2026-12-26T17:13Z On 12,000 generated files the two readers shared one pass. Single, burst and steady edits needed 1, 8 and 1 repairs. The T1479 listing-only controls still missed 1, 8 and 1 entries.
  - A change during the very last lookup first gave both readers an outdated value. They withdrew it when the watch spoke and agreed with fresh reads 77 ms after the edit. A writer pausing 130 ms between edits did not extend the 1.2 second deadline.
- 2026-12-26T17:15Z Mounted the size and date order controller twice without a window. Filtering and reversing the comparison share the same metadata. The checked states distinguish an empty result, one unreadable entry and a stopped reading.
  - Six focused cases pass, including a held result across file replacement, simulated brief pauses, watch loss and 24 repairs spread across two batches.
- 2026-12-26T17:16Z Two generated names sharing a file on macOS both received a notification after a write through one name. Both rows went from 1 to 16 bytes.
  - When the controlled watch delivered only the written name, the other kept its old size and time in both readers. Leaving and taking a new reading corrected it. The shared reading cannot detect a silently missed name.
- 2026-12-26T17:19Z The private candidate now uses the file and device numbers from its existing lookups for multiply linked entries. Delivering just one name refreshed both rows with the same size and time. A separate unrelated file incurred no extra lookup.
  - A 25-name group stopped before any repair, and an edit racing a first measurement stopped without publishing. An edit for which the watch sends no name at all remains undetectable if no event arrives.
- 2026-12-26T17:20Z The candidate replayed all 17 generated conditions. Both readers shared a 12,000-name baseline and agreed with independent size and modification-time checks after bounded repairs. The 24 visible rows took 0.83 ms for the single edit, 14.89 ms in the burst and 1.19 ms with a steady writer on this run.
  - Closing the last reader stopped new work. Watch loss, an unnamed change, too many names or retries, and exhausting time all stopped the reading. Files types passed. The folder suites passed 49 checks with 17 platform skips. No previews, preferences or Kit changes.
- 2026-12-26T17:20Z checked: Two readers of one folder share the work. After a single edit, a burst and an edit during the last lookup, both readers withdraw outdated results and agree with a fresh reading. Bound outstanding requests and retries.
- 2026-12-26T17:20Z checked: Handle changes with no name, watch loss, replacement, budget exhaustion and either reader leaving. No partial reading appears complete. Show the cost on generated files and leave the preview and stored preferences unchanged.
- 2026-12-26T17:21Z Private review patch and replay notes are ready on kit/t1726-reading from 51b1cafe4. The patch reverses cleanly against the checked files. The candidate leaves the visible List and Name order unchanged.
  - Linux watch behavior, a change with no delivered event and the visible handling of stopped or partial order remain outside this comparison.
- 2026-12-26T17:22Z I applied the four files independently to a3b50701b. Strict types and 49 folder checks passed, with 17 platform skips. In 17 trials on 12,000 files the two readers agreed with fresh measurements after 81, 130 and 114 ms for single, burst and steady edits. The controls missed 1, 8 and 1 changes.
  - One delivered name updated both hard links to 16 bytes. A group of 25 stopped without issuing repairs. A watch that delivers no event can still leave a stale reading.
- 2026-12-26T17:22Z blocked: Keep this private until the T1133 List design is settled. Connect the visible sort, decide how to show incomplete readings and verify the integrated change on both Linux architectures then.
- 2026-12-27T12:59Z unblocked: T1133 approved on 27 December. Bring the folder reader and the approved list together.
- 2026-12-27T12:59Z T1133, T1479 and T1726 now need a common integration branch. Start from the current launcher and shared Table. Keep the sample branch unchanged.
- 2026-12-27T13:05Z started: Connecting the shared folder reader to List. Checking how a delayed or interrupted reading affects the active heading, selection and visible rows.
- 2026-12-27T13:07Z Reapplied the bounded reader to the current Files cache, keeping its newer handling of folders that are still opening. The reader is shared by windows showing the same listing.
- 2026-12-27T13:12Z The integrated Files type check passed. The first folder, reader, navigation and table run passed 92 checks with 20 platform skips. I added a live table replay with a delayed lookup, a missed value, an edit and an unnamed change.
- 2026-12-27T13:18Z The integrated reader passed the two-window, hard-link, interruption, replacement, retry and bounded repair cases on the Mac. A pending replacement now withdraws the old cell before its next lookup completes. A completely missed watch event still cannot trigger repair.
  - The separate directory limit and queue refinements stay in T1999 and T2012.
- 2026-12-27T13:22Z Checking how pending and incomplete results look with the approved table widths. Using generated readings in an offscreen drawing.
- 2026-12-27T13:25Z In offscreen renders the three pending rows kept their names and showed ellipses. The indicator stayed on Name while waiting and after an interruption. Both status messages fit at 680 pt.
  - One failed archive moved last after the other details arrived. The indicator moved to Modified or Size and both missing cells read Unknown. The selected map remained highlighted.
- 2026-12-27T13:27Z Repeated the three integrated examples with only the saved window and folder cache supplied. Files ran its own visible detail and sorting hooks. All 12 PNGs matched the integrated examples byte for byte across both themes and scales.
  - The generated cache controls timing. This comparison does not exercise Linux folder notifications.
- 2026-12-27T14:11Z The shared reader and its Files tests are in signed 8976cc914 with T1133. My combined replay with T2076 passed. Verify both Linux targets in the joint run before landing.
- 2026-12-27T14:11Z blocked: Waiting for the joint run with T1133 and T2076, then verify the shared reader on main.
- 2026-12-27T15:47Z blocked: The first Kit 42 run caught missing dates and sizes on the first frames. Waiting for the corrected List, both Linux targets and the shared reader on main.
- 2026-12-27T18:41Z On main with 993d12960 (the framework's forty-third version). The whole run 52149312574 was read job by job on both processor types and macOS. Apps' coordinator verifies and closes.
- 2026-12-27T18:48Z unblocked
- 2026-12-27T18:48Z The shared reader landed in 8b628d1f8. Checked the complete Files tree at 993d12960 against the reviewed one. Both Linux unit logs in 52149312574 pass both widths through changes, retries, stops and selection. First frames also passed with T2076.
- 2026-12-27T18:48Z done

## Result

Readers now share the sort work and withdraw stale results on edits. Both Linux targets passed with the current Files tree and thumbnail cache. Landed in 8b628d1f8.
