---
id: T1207
title: Files — Open a folder when the reserved window database is unavailable
status: done
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-28T11:43Z
parent: T856
---

## Goal

Files normally remembers each window across restarts (D501). In T1206 it could read Home but opened no browser when the window database was full or busy. That can keep someone from freeing space.

Decide what a new window can offer in this situation. Never overwrite a saved window, substitute a different folder for a failed restore or retry a file operation automatically.

## Choice

If Files cannot create or open its reserved window database, should it still let you open a folder to free up space?

The reserve you chose stays. This case can happen before the first allocation or while another process holds the database.

I recommend a temporary window with a notice that its position and folder will be forgotten. The same reactive database runs in memory. File changes are real. Transfers still need their normal saved record.

A failed Restore would never open a different folder. Once storage recovers, a new launch could save again. No refused file operation would restart.

1. Open a temporary window with a notice
2. Offer a choice of a temporary window or Retry
3. Show the problem and offer Retry only

Lean: 1

## Answer

- 2026-12-28T10:47Z option 2: Offer a choice of a temporary window or Retry; Temporary window doesn't need a notice. This is an edge case.

## Thread

- 2026-12-26T12:08Z agent: OS confirmed there is no reserve today. T1632 is measuring how much room small writes need when either the account or the whole disk fills up, including after a snapshot. One option is a small file in each app’s cache that Kit can release before retrying the database write.
  - I’ll keep windows in the database and report what the tests show. A reserve helps with space. It cannot guarantee every write succeeds.

## Done when

- [x] Record how Files should handle a new window when the window database is full or busy, including what to do after storage recovers.

## Log

- 2026-12-24T03:48Z started
- 2026-12-24T03:48Z asked: When Files can read a folder but cannot save a new window, should it open a temporary window so you can free up space?
  - I recommend opening the requested folder with a notice that this window will not reopen after a restart. Closing it and opening a new window would try normal saving again. Existing saved windows would stay intact.
  - Only the window’s place and layout would be temporary. Changes to files would be real.
  - (1: Open a temporary window with a notice; 2: Offer a choice between a temporary window and Retry; 3: Show the error and offer Retry only)
- 2026-12-24T04:01Z T1208 reproduced the proposed fallback in 18 controlled cases, including a copy, a Save dialog and returning to normal storage. Existing saved windows stayed intact.
  - An unreadable database and exhaustion of the physical disk remain untested. No fallback ships yet.
- 2026-12-26T11:23Z answered: Not sure this will be possible if we drive open windows through reactive UI on the db. Are there other ways we could ensure that we always have a little bit of buffer space for the DB so that small writes never fail?
- 2026-12-26T12:01Z A small reserve could help with a full account. It cannot guarantee the next write succeeds.
  - SQLite may need space for several pages or wait for another writer. I asked OS what space can stay available for this case. Keep the saved window model while we check.
- 2026-12-26T14:19Z blocked: OS T1632 is measuring the account and disk limits, including the first database write after a snapshot. Keep the saved window model pending those results.
- 2026-12-26T14:49Z Read the full T1632 measurements. The failure occurred when the account filled up. Filling the host disk alone left writes working where the account still had room.
  - The current shared index can crash the writer. Keeping it in memory returned a storage error.
  - Files currently shares windows.sqlite with transfer requests. Reported the need to preserve transfer history and simultaneous readers to Kit and OS. D513 stays in force pending Q538.
- 2026-12-26T14:49Z asked: Should apps set aside about 1 MB each for window positions, open folders and panel sizes?
  - These would still live in a reactive database and survive restarts. Restoring a backup on another machine would lose those details.
  - In the full-account trial, a running app crashed on its first write with today’s database setup. A 4 MB reserve file helped until another program competed for the freed space. Only 281 of 1,000 writes then succeeded.
  - A small database with its own space already allocated completed 200 of 200 updates in every case tried. I recommend that approach for window state alone. Drafts, settings and transfer records would keep their history and backups.
  - This cannot guarantee every write. The trial updated existing rows on a test kernel. We still need to check creating windows, restarting after a clean close and opening the app for the first time with no space left.
  - (1: Reserve space for window state and leave it out of history and backups; 2: Keep window state in backups and handle full storage in the app)
- 2026-12-26T14:50Z reworded the title; it was: Files — Open a temporary window when Files cannot save its place?
- 2026-12-26T14:50Z A normal exit that deletes SQLite’s write-ahead log left no room to recreate it on a full account. Include reopening after a normal exit and a second live session in the trial. The regular data path needs a separate fix for the crash.
- 2026-12-26T14:54Z reworded: Should apps set aside about 1 MB each for window positions, open folders and panel sizes? The reactive database would still bring them back after a restart. A backup would no longer restore those details.
  - I recommend reserving that space for window state alone. Drafts, settings and transfer records would keep their history and backups.
  - With the account full on our own kernel, the current database setup crashed a running test app on its first write. Kit is addressing that separately. A small database with space allocated in advance completed all 200 updates in each test, even with another writer filling the account.
  - A reserve file alone can lose its freed space to another app. In an earlier trial only 281 of 1,000 writes succeeded that way.
  - We tested updates to existing rows. We still need to check new windows and clean restarts. A first launch with the account already full has no space set aside yet.
  - (1: Reserve space for window state and leave it out of history and backups; 2: Keep window state in backups and handle full storage in the app)
- 2026-12-26T14:54Z The target system repeated the crash on the first running write. The small state database completed 200 of 200 updates in each of the three cases tried. These were existing rows in a 256 MB test account. Kit T1694 is checking the regular database independently.
- 2026-12-26T15:02Z In OS’s second trial on the target, the proposed SQLite mode returned an ordinary full error. Both connections made all 200 state updates in three cases with the log retained.
  - When the same process also read the database as a plain file, a second program could write and only 15 of 28 acknowledged rows remained. The integrity check still passed. This is a test of the proposed mode, not the current product. I flagged that case to Kit and OS on T1694. No storage policy changed.
- 2026-12-27T00:27Z T1863 reproduced the launch limits on the current Files path. Existing saved state could still open at a page limit, including an overlapping Restore with T1841. A first launch that cannot create the schema or obtain the writer lock fails before Files can accept requests. The storage choice remains open.
- 2026-12-27T12:55Z answered: option 1 (Reserve space for window state and leave it out of history and backups); I'm fine to reserve space, and I really don't think we should optimize anything related to backups/history. It's 1MB, who cares.
- 2026-12-27T12:57Z The owner selected option 1. Reserve space for window state and exclude it from snapshots so it stays usable. Leave backed-up app data alone. OS T2062 and Kit T2063 cover the folder and database.
  - The first launch with an account already full has no reserve. That case is distinct from losing space after setup.
- 2026-12-27T12:57Z D554 records the reserve and refines D513. A first start can still fail to create the database. In T1208 a temporary view left saved windows intact. T1863 reproduced a first-start failure before the launcher could accept requests.
- 2026-12-27T12:57Z blocked: Check first launch, a busy writer and a clean restart with the supported error and state interface (Kit T2063). Keep saved windows intact and never retry a file operation on recovery.
- 2026-12-27T14:27Z unblocked: Kit has published the first state interface on its T2063 branch. Compare the new and existing windows with this candidate before wiring it into Files.
- 2026-12-27T14:27Z started: Replay first launch and restart with the candidate API using generated state. Confirm which requests Files can safely honor.
- 2026-12-27T14:28Z Checking Files at 6a915091a against Kit f8399e9ba. The candidate’s SQLite log switch can run on its own in the generated folder. The trial will keep the transfer store on the existing data connection and send only the window controller to the candidate.
  - The current FilesWindows constructor still asks for a writer even for schema v7. Also checking whether the database can open while this later step fails.
- 2026-12-27T14:29Z The isolated native SQLite extension from f8399e9ba loaded into the existing Node runtime. A new generated state database retained a 543,872-byte write-ahead log after its last connection closed.
  - Using a distinct database name for state avoids a collision with data/windows.sqlite on the Mac fallback. No application windows or real volumes are involved.
- 2026-12-27T14:30Z The window and transfer tables share windows.sqlite today. I checked that Kit’s candidate can rebuild a damaged state file in the ordinary data folder on macOS. Use a separate filename before trying the new interface. Verify old transfer records on restart.
- 2026-12-27T14:31Z The first seven cases passed. A two-page SQLite cap at initial allocation produced FULL (13), which openState returned as noRoom. A separate connection holding a writer left openState usable on an existing store, then the FilesWindows constructor failed with BUSY (5) before launch registration.
  - Once running, Files refused a fresh Open under both failures and honored the overlapping Restore with its exact placement, folder, selection and layout. A clean second process recovered the new window with all four generated transfer records unchanged and zero starts.
  - Checking the Mac fallback with separate basenames in data and a second process holding the state file.
- 2026-12-27T14:33Z All nine cases matched twice with Kit’s actual SQLite log extension. A second process holding the store returned inUse. Under the Mac data fallback, browser-state.sqlite restored twice in one process. All three durable records in windows.sqlite stayed unchanged and a prior pending request could not be claimed.
  - A blocked transfer insert invoked the controlled producer zero times after relief. A different explicit request invoked it once. The clean process restart left all four records unchanged with zero starts.
  - This tests first window-store allocation with durable data already working. No full disk, inaccessible durable database, UI or Linux reservation was tested. Replay and details are in build/t1207-state.
- 2026-12-27T14:33Z Proposed for review. Use a distinct window filename and keep transfers in backed-up data. Check both state opening and controller initialization. An exact Restore can use readable saved state. A failed Restore should open nothing else.
  - For a separate new Activate or verified Open when only window storage is unavailable, a private browser can last until close. Keep existing visits intact, including an overlapping matching Restore after a refused Open.
  - Try persistent state on a later explicit launch or restart. Recovery alone must never copy private rows into saved windows or reissue file operations. A missing durable store cannot authorize transfers.
- 2026-12-27T14:33Z checked: Record how Files should handle a new window when the window database is full or busy, including what to do after storage recovers.
- 2026-12-27T14:34Z I reproduced all nine cases. With a second process holding the writer, the call to open the window database took 5,274 ms to return inUse. Sent the measurement to Kit. This was on the Mac with generated databases and the transfer store available.
- 2026-12-27T14:34Z started: Reviewing the last case D554 leaves open. The reserve stays in place. A new window can use the same reactive model in memory if the reserve is unavailable.
- 2026-12-27T14:34Z asked: If Files cannot create or open its reserved window database, should it still let you open a folder to free up space? The reserve you chose stays. This case can happen before the first allocation or while another process holds the database. I recommend a temporary window with a notice that its position and folder will be forgotten. The same reactive database runs in memory. File changes are real. Transfers still need their normal saved record. A failed Restore would never open a different folder. Once storage recovers, a new launch could save again. No refused file operation would restart. (1: Open a temporary window with a notice; 2: Offer a choice of a temporary window or Retry; 3: Show the problem and offer Retry only)
- 2026-12-27T14:34Z reworded the title; it was: Files — Should apps reserve space for window state when an account fills up?
- 2026-12-27T14:34Z unchecked: Record how Files should handle a new window when the window database is full or busy, including what to do after storage recovers.
- 2026-12-27T14:34Z The trial confirms that a temporary window is feasible. Keep the behavior open until the owner chooses how to handle a fresh launch.
- 2026-12-27T14:34Z Kit accepted the startup delay in T2063. It aims to report an unavailable store within 100 ms. Retest with a separate writer once that change is available.
- 2026-12-27T14:47Z Kit reports a 50 ms wait on fad6fc98f. Repeating the same held-writer trial against that branch while the fallback question remains open.
- 2026-12-27T14:48Z Both replays with fad6fc98f reported inUse in 58.4 to 84.5 ms across ten calls with a second process holding the state database. All nine scenario outcomes still matched the earlier trial.
  - A separate connection in the same process is a different case. It opened successfully, then the first Files schema transaction waited 1,093 to 1,113 ms before failing. That is the intended one-second writer wait. Files must still handle the first write failing. These times are for the calls on the Mac, not the full launch.
- 2026-12-27T16:29Z OS T2062 landed in fc0859799. The new directory is for small state on a full disk. Keep transfer records in backed-up data. The choice of what to show when the store is unavailable remains open.
- 2026-12-27T16:42Z Do not use openState in Files until Kit T2063 is repaired. In T2130 a failed allocation on one connection removed the folder another connection had saved and closed. The second connection had already read it back.
  - Kit confirmed the ordering and marked the API unavailable in c8de522f3. Current apps do not call it. Recheck the fix before moving any saved window. The four transfer records and earlier window in the separate database stayed intact.
- 2026-12-27T16:50Z T2130 reproduced the loss on 0ee44f5af. Nine simulated cases passed on Kit repair 884d19468, including a retry against partial files. Wait for Kit to clear T2063 and test the installed version. The owner’s choice in Q545 remains open.
- 2026-12-27T16:59Z T2136 reproduced the journal change and found a second case. Opening with the old caller moved a later version out of its log into the main file before refusing it.
  - Kit c407b4445 with the private Files caller left all four newer databases unchanged in my replay. Handle the version error across open and initialization after T2102 lands. The launch fallback in Q545 stays open.
- 2026-12-27T17:34Z T2151 prepares the T2136 open guard against Kit 43. Keep version refusal separate from an unavailable window store. This does not pick a fallback or change what appears on launch.
- 2026-12-27T19:34Z Kit cleared openState on main at 993d12960 after 31 checks on each Linux target. An installed image test on a full disk remains.
  - T2177 will try the migration alongside an older queue that is still finishing a copy. The launch choice stays open.
- 2026-12-27T19:40Z In T2177 moving window state before a copy result reached the database left it marked incomplete. Waiting until the result was saved and the older connection closed kept both windows and the answer. All 13 generated cases passed with no repeated start.
  - Kit reopened T2063 for a separate two-writer case on a full disk. One of 400 writes failed on arm64. Use one startup owner and recheck on the image. Q545 remains open.
- 2026-12-27T20:20Z In T2187 the current queue could ask to quit after a temporary writer lock left an observed result unsaved. The trial retried only the result write. When the lock cleared, both connections saw the same answer before Quit. No file action repeated.
  - A persistent lock left the claim uncertain. Check the committed row and the live owner before migration. This does not choose a shutdown policy or resolve Q545.
- 2026-12-27T20:24Z T2151 landed in 01f448c93. Both Linux targets refused newer databases before changing the journal. Check the installed rollback separately from the full disk and busy cases. Q545 remains open.
- 2026-12-27T21:23Z Kit T2063 landed the multiple-writer fix in d79390f20. The full-volume checks with two and three writers passed on both Linux architectures. Keep a single startup owner for the opening race.
  - The installed image still needs its full-volume check. Q545 remains open.
- 2026-12-28T10:47Z answered: option 2 (Offer a choice of a temporary window or Retry); Temporary window doesn't need a notice. This is an edge case.
- 2026-12-28T11:41Z The owner, 28 December 2026, chose “Offer a choice of a temporary window or Retry”.
  - “Temporary window doesn't need a notice. This is an edge case.”
- 2026-12-28T11:43Z checked: Record how Files should handle a new window when the window database is full or busy, including what to do after storage recovers.
- 2026-12-28T11:43Z Recorded the choice and recovery behavior in D561 and the Files spec. T2370 covers the interaction and installed checks after the launcher changes in T1709.
- 2026-12-28T11:43Z done

## Result

D561 records the choice of a temporary window or Retry. The temporary visit leaves no ongoing notice. A fresh launch tries saving again. T2370 covers the interaction and the installed storage failure and recovery tests.
