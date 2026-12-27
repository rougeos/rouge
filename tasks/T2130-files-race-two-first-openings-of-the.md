---
id: T2130
title: Files — Race two first openings of the reserved window store
status: done
owner: apps-reserve-open
area: apps
created: 2026-12-27
updated: 2026-12-27T16:50Z
parent: T1207
---

## Goal

OS T2062 has landed. Kit T2063 changed the first open when another client reaches the store at the same time. Check the Files caller through schema creation and its first saved folder.

Use only generated temporary data and the existing test harness. Leave the fallback question, migration policy and visible design open. Do not fill a real disk.

## Done when

- [x] Try two first openers and a later retry. Check the window schema, successful saves, lock delays and whether transfer data changed.
- [x] Compare Kit’s current candidate with the Files caller. State what ran, what was simulated and what must still run on an image.

## Log

- 2026-12-27T16:30Z started
- 2026-12-27T16:31Z Kit 0ee44f5af can report a new store to both callers. Files checks the schema version under a writer lock, then saves a folder in a separate transaction. I will time the three steps independently and check both stores after closing them.
- 2026-12-27T16:33Z On 50 new stores, both clients were told the store was new in every pair. The actual Files constructor serialized the version check. All 100 folders and placements survived re-opening, the schema matched v7 and all four durable requests matched.
  - The first 25 pairs met at each step. The rest ran straight through with varied starting delays. Opening took 7.7 ms at the median and up to 128.7 ms. This includes initial allocation.
- 2026-12-27T16:34Z A peer holding the first schema commit let the second connection open in 0.7 ms. The constructor then returned BUSY after 1,080 ms before launch registration.
  - A hold at the first folder commit produced a refused Open in 1,090 ms. Releasing the lock alone saved nothing for that caller. A fresh request saved the folder beside the peer’s.
- 2026-12-27T16:35Z Holding Kit’s first allocation before commit gave the second thread inUse after 1,106 ms. A separate process holding the file gave inUse after 72 ms. Both retries preserved the first folder.
  - A two-page limit returned noRoom on the first allocation. Removing only that test limit let the next start save. Checking whether another waiting first opener changes this result.
- 2026-12-27T16:35Z checked: Try two first openers and a later retry. Check the window schema, successful saves, lock delays and whether transfer data changed.
- 2026-12-27T16:36Z Found a failure when two callers open a new window store and one lacks space. With a generated SQLite page limit and a controlled pause, the other caller saved and read back its folder. On retry that window was gone. The legacy window and all four durable transfer requests still matched.
  - Reported it for Kit review. Checking the saved folder on a new connection before resuming the first caller.
- 2026-12-27T16:36Z blocked: Waiting for normal memory pressure before confirming whether the folder was reopened before the failed caller resumed.
- 2026-12-27T16:37Z unblocked: Normal pressure returned. Checking the real launch response and re-reading a saved row from a fresh connection.
- 2026-12-27T16:37Z Confirmed the lost window after an accepted Open, clean close and successful read by a fresh connection. The same folder survived when the second caller waited for the first to finish. No transfers started. Reported the ordering to the Apps coordinator for Kit.
  - Two complete runs each restored 100 of 100 normal saves. Keep setup with one opener, handle startup and write failures independently and leave transfer history in data. Treat isNew as an observation only.
  - The trial used Kit’s real extension, SQLite and Files startup on macOS. Generated folders, a stand-in host and a page limit model the failure. Repeat with actual account limits, launch and restart on both installed Linux targets. Fallback and migration stay open.
- 2026-12-27T16:37Z checked: Compare Kit’s current candidate with the Files caller. State what ran, what was simulated and what must still run on an image.
- 2026-12-27T16:41Z Kit confirmed the cleanup race and marked openState unavailable in c8de522f3 while T2063 is repaired. I found no call in apps on that revision. The independent replay is waiting for normal Mac memory pressure.
- 2026-12-27T16:44Z The Kit source on main matches the tested code. I traced the two-page limit and pause to the test connection only. Kit closes that connection before removing files by name on the earlier isNew result. The controlled second launch had already closed and a fresh reader confirmed the folder.
  - All nine cases retained four transfer records and the earlier window. None started a transfer. The full replay records an observation even if the folder disappears, so inspect lostConfirmedWindow rather than the exit status.
- 2026-12-27T16:46Z An independent SQLite-only control reproduced the missing row after the two-page limit and the delayed removal. The row survived both serial opening and keeping the partial file. This control used Python SQLite and generated data.
  - Kit’s repair at 884d19468 keeps the file on a full error. Recheck the full caller against that version when the Mac can run the small extension build.
- 2026-12-27T16:50Z I repeated the original failure with the Files caller after memory pressure eased. The saved folder and both files disappeared on 0ee44f5af. On 884d19468 the folder survived. The simultaneous start that had reported ENOENT saved its own window too.
  - The repair changed the table creation statement and retained the partial files on a full error. Adjusted the test pause and that file expectation, then required successful recovery in all three orderings. All nine scenarios passed, including 100 normal saves in 50 pairs. The four transfers and previous window stayed intact.
  - Opening behind another process took 71 ms. Holding allocation, schema or the first write in the same process cost 1.08 to 1.22 seconds. No installed Linux or real capacity test here.
- 2026-12-27T16:50Z done

## Result

The original code removed another opener’s saved window after running out of space. The Kit repair retained it, including after a clean close and independent read. All 100 ordinary saves and all nine scenarios passed on the repair branch.

This was a macOS trial with a generated SQLite page limit and a stand-in host. T2063 and T1207 still cover the landing and installed system.
