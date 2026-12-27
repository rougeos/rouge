---
id: T1442
title: Files — Release the original when a thumbnail lookup is canceled
status: done
owner: Files thumbnails agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:21Z
parent: T524
---

## Goal

The T1439 trial canceled two thumbnail lookups in different windows. Both Files slots and both original files remained busy until the cache replied. A cache lookup uses file facts only. It does not borrow the open file.

Compare this with the helper that really reads the file. Keep the existing ownership rule for a helper in use.

## Done when

- [x] Reproduce with two windows and a store slow to acknowledge cancellation. Navigate away and check when the old files close, when new pictures appear, and what the delayed reply can affect.
- [x] If canceled lookups can block the next folder, prepare a small nonvisual correction. Bound outstanding work across queues sharing the store, handle late results and rejections and check the next visit after recovery. No timeout or disk policy change.

## Log

- 2026-12-24T12:26Z started
- 2026-12-24T12:27Z The shared queue has two background slots. FolderCache closes each file when its reader returns. I will hold one lookup open per window, navigate both windows to other folders with the same file names and check for publication before either old lookup settles.
- 2026-12-24T12:28Z Reproduced on fe7f6d037 in two headless windows with a shared store. After both windows changed folders and both aborts arrived, a 150 ms hold left both originals open. Neither next picture started opening or decoding.
  - Releasing one late hit and one late rejection let the same-name JPEG in the next folder appear in both windows. The queue returns a slot only on reader settlement, so the lookup can hold it indefinitely.
- 2026-12-24T12:28Z checked: Reproduce with two windows and a store slow to acknowledge cancellation. Navigate away and check when the old files close, when new pictures appear, and what the delayed reply can affect.
- 2026-12-24T12:29Z With the change on fe7f6d037 both old handles closed. Two headless windows then displayed ten JPEGs across five folders with both canceled lookups still outstanding and no extra get calls. The five RGBA digests matched the baseline.
  - A late hit and rejection left both current images untouched. Revisiting a folder used two hits with no decoder. The first unit regression setup replaced its own pending mock, so I am assigning each reply after the previous request starts.
- 2026-12-24T12:31Z The corrected regressions passed, including a canceled decoder keeping its borrowed file through settlement. Files types passed. The six focused macOS suites passed 110 with 28 platform skips.
  - Three paired Linux replays held the old replies about 150 ms. The last old handle closed 0.93–1.18 ms from navigation with the patch and the next pair published in 12.53–16.15 ms. Before, both waited for the delayed replies. All 26 opens and 12 image registrations were released in each replay.
  - The bound covers two outstanding gets for a shared store in one process. An active row can still await an unresponsive lookup. No timeout, persistence or decoder change.
- 2026-12-24T12:31Z checked: If canceled lookups can block the next folder, prepare a small nonvisual correction. Bound outstanding work across queues sharing the store, handle late results and rejections and check the next visit after recovery. No timeout or disk policy change.
- 2026-12-24T12:31Z blocked: Prepared the focused diff and before and after replay for Apps coordinator review.
- 2026-12-24T12:31Z I checked the archive and repeated both runs. All five image digests matched. With the correction the old originals closed in 1.72 ms, the next pair arrived in 14.05 ms and the old replies arrived at 154.4 ms.
  - Signed 4cc7c1b0a. A slow lookup still in view can wait. An actual decoder retains its file until it settles.
- 2026-12-24T12:31Z blocked: Awaiting the combined T1435 verification and landing.
- 2026-12-24T12:38Z unblocked
- 2026-12-24T12:38Z blocked: T1435 is checking the five reviewed changes together in 51586620078 at 080c3257c. Awaiting both Linux results and comparison on main.
- 2026-12-24T13:21Z unblocked
- 2026-12-24T13:21Z Verified 4cc7c1b0a in the combined change 080c3257c. Run 51586620078 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at efb00ccaa with that build. T1435 records the jobs.
- 2026-12-24T13:21Z done

## Result

Leaving a folder releases open originals and reader slots even if the thumbnail store has yet to reply. An obsolete reply cannot update the new listing. Landed in efb00ccaa.
