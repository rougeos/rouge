---
id: T2370
title: Files — Offer a temporary window or Retry when window storage fails
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2027-01-01T16:21Z
blocked: Needs the installed desktop 85 Files on both processors. Test busy storage, a full disk and recovery. Keep the reserved storage move separate until its interruption and rollback checks cover T2920.
parent: T1207
preview: canvas kit/t2370-temporary-window: Apps/Files/No space to save a window; Apps/Files/Window storage is busy
---

## Goal

After the T1709 launcher change, cover an unavailable window database at first use and when opening another window. Follow D554 and the answer in T1207. Verify that saved visits and transfer records remain intact. Keep an incompatible version and a failed Restore distinct.

## Thread

- 2026-12-29T14:18Z agent, iteration 1: You can read the folder, but Files can’t save where the window was or how you arranged it. Is it clear what you’ll keep if you choose Open Temporary Window?
  - Try Retry in both examples. The disk stays full for Downloads, so you can still choose a temporary window. The busy period ends for Documents and Retry opens it. Cancel leaves the folder selected in Home.
  - In either example, Open Temporary Window opens the folder without a banner. Changes to files would still count. These examples use sample folders and leave your files alone.
- 2026-12-31T06:19Z owner: Yes that's good. I want to make sure we're still working on the approach of reserving space so that this pretty much happens, but considering that it's the one way to delete files, it's acceptable to have a backup.
- 2026-12-31T06:19Z agent, state: I’ll keep the approved dialogs as the fallback and check the current work on reserved space with OS. I’ll also verify that a temporary window can free space without losing saved visits or transfer records.
- 2026-12-31T06:53Z agent: Yes. The system and Kit already set aside about 1 MB per app for window state. On a full account, all 200 small changes saved even while another app kept filling the disk.
  - Files still stores windows and transfer records together. I’ll move window state into the reserve while keeping transfers in backed-up storage. The approved temporary window is the fallback if saving still fails.
- 2026-12-31T06:55Z agent, state: no answer needed: the approval above stands; the last message was for information

## Done when

- [x] Review the choice between Retry and a temporary window with the owner. No standing notice in the temporary window. Keep the requested folder and let another launch try normal saving.
- [ ] Check the installed app through a busy database, a full disk and recovery. File changes persist, transfers need their durable record and no failed operation replays. Verify rollback against a newer database separately on both architectures.

## Log

- 2026-12-28T11:44Z blocked: Waiting for the T1709 window launcher to land before reviewing the failure choice. Keep the production launcher and transfer checks together.
- 2026-12-28T11:54Z unblocked: The two-window launcher is on main at b34265fc0. The next design review covers Retry and a temporary window without an ongoing notice.
- 2026-12-29T06:56Z D282 assigns the pre-migration copy to Kit in T2554. Use its result when an older Files version finds a newer database. Keep this separate from Retry or a temporary window after a storage failure.
  - Check that the person learns which later edits are absent before choosing the earlier copy. Keep the newer database intact and never merge the two or replay transfers.
- 2026-12-29T11:13Z The T2554 Files change explains an upgrade that cannot keep a copy and a newer version that cannot be read. Kit asked us to withhold the earlier copy until work saved in it can survive the next upgrade. Retry and temporary browsing still need review for a failed window save. The installed checks remain open.
- 2026-12-29T11:17Z Next Files change after the desktop 72 startup work at 65d2a9cf16. A person with a full disk may need Files itself to make room. Review both choices from D561 on a readable folder. Keep the temporary window quiet and retry only opening a window. Transfers must still have a durable record.
- 2026-12-29T14:10Z started: Desktop 72 is on main. Start the owner review with a readable folder and a window that cannot be saved. Keep a full disk and a busy database separate from an incompatible database or a failed restore.
- 2026-12-29T14:12Z The existing Files canvas already has sample Downloads and Documents folders. Use them for two window requests so a failed Retry can be compared with a successful one without touching saved visits.
- 2026-12-29T14:14Z Drafted “No space to save a window” and “Window storage is busy” in the Files canvas. Cancel leaves the selected folder in Home.
  - Retry simulates a full disk that stays full or storage becoming available. Open Temporary Window goes straight to the requested sample folder.
  - The launch and transfer code is unchanged. The coordinator will check the views before posting the iteration.
- 2026-12-29T14:17Z The preview renders a full disk with Downloads selected and a busy store with Documents selected. Checked the first frames and wording in light and dark at normal size. The canvas uses sample folders. There are no changes to launching or saving.
- 2026-12-29T14:18Z preview: canvas kit/t2370-temporary-window: Apps/Files/No space to save a window; Apps/Files/Window storage is busy
- 2026-12-29T14:18Z blocked: Waiting for feedback on the two dialogs in iteration 1. Check that a temporary window explains what Files forgets and that file changes still count.
- 2026-12-31T06:19Z Owner, 2026-12-30 in the design thread
  - Yes that's good. I want to make sure we're still working on the approach of reserving space so that this pretty much happens, but considering that it's the one way to delete files, it's acceptable to have a backup.
- 2026-12-31T06:19Z unblocked: Iteration 1 approved. Check the OS reserve and move the temporary window fallback from the preview to the installed Files path.
- 2026-12-31T06:53Z started: The owner approved the fallback. Check how to separate saved window state from the transfer journal without risking restored visits or replaying transfers.
- 2026-12-31T06:55Z The migration trial used schema 7. Files now uses schema 8, including the run and explicit close markers. Preserve both when checking a move to the reserve.
  - The trial could not tell a restored older backup from a first upgrade. The temporary window can be checked without moving anyone’s saved rows.
- 2026-12-31T06:55Z no answer needed: the approval above stands; the last message was for information
- 2026-12-31T06:56Z The temporary browser can keep its own window in memory and use the session’s normal transfer journal. With no journal, Files must block transfers explicitly because the queue can otherwise start work without recording it.
  - Kit reserves 512 KiB for rows and the same for the log. Check oversized saved visits and interrupted migration before retiring any original rows. This was a source review only.
- 2026-12-31T07:00Z Start with the approved Retry and temporary window on a failed new window write. Keep the existing v8 data file, durable transfer admission and newer-version refusal intact. Then cover failure before startup. An older backup without reserved state still needs a separate decision before moving any visits.
- 2026-12-31T07:02Z The launcher keeps a pending folder read and queued Restore offers on each browser. Hold that request through the choice and use a separate memory database for each temporary window.
  - The transfer queue already belongs to the session and can keep its durable journal.
- 2026-12-31T07:07Z Five launcher checks passed with generated folders. A second SQLite writer triggered Retry. A page limit triggered the full-disk choice and another failure on Retry.
  - A later Open saved normally while a temporary window stayed open. Cancel, folder removal and session end kept the offered Restore row.
- 2026-12-31T07:10Z A windowless start had no loading frame to remove on Cancel. The dialog now closes in that case. Cancel during a pending Retry and closing its caller also prevent later opens.
  - With the journal locked, a temporary browser’s session started no copy. A later accepted test copy kept its claim and result through window close.
- 2026-12-31T07:11Z Prepared the approved dialog and new-row fallback for review on kit/t2370-live. Two temporary browsers held separate memory connections. Closing one, ending the session and canceling a late open released them.
  - Four focused suites passed 240 checks. Twenty Linux or native cases were skipped here. Type, component structure, lint and both translation catalogs passed.
  - The format check flags the same eight files in the original sources and approved preview. Installed Linux checks, initial storage failure and the reserve move remain separate.
- 2026-12-31T07:12Z During review, a new check caught an upgrade while the private database was opening. Files still answered with a temporary window ID after the old writer committed a newer version. Moved the version check after the last wait. The request now fails, closes the private connection and leaves the upgraded database intact.
  - The four focused suites passed 241 checks on macOS with 20 platform skips. Types, translations and lint passed. The same eight files had formatting differences in the baseline or approved preview. Keeping the surrounding style.
- 2026-12-31T07:13Z Signed 8323cf27c5 is on kit/t2370-live. The dialog matches the approved one byte for byte. Runs 52921660460 and 52921668237 use the matching Kit build from 52918722182 for Files types, catalogs, native tests and the app build. Budget two minutes plus ten, through 07:25 UTC.
- 2026-12-31T07:14Z Separate arm64 window trial 52921832753 opens the Files bundle after a windowless start under a real SQLite write lock. Check that both buttons appear and each opens the requested folder. Only Retry after the writer releases should save a row. These are generated files in a hosted Linux desktop.
- 2026-12-31T07:15Z The first Linux runs each had one failure. Both returned false for an upgrade during open. The test inspected the window count before React had applied the close. Moved the wait for the answer inside the React update and kept the zero-window assertion. Repeating both architectures.
- 2026-12-31T07:17Z On both processors the first pointer trial stopped before a click. A writer outside Files cannot share its process-private database. Repeat using a second ordinary Kit connection in Files and read saved rows from a copy. The launcher tests are repeating in 52922123489 and 52922130388 at 60364223a2.
- 2026-12-31T07:17Z Compared the tested change with the desktop 85 group at 8c8774d9c4. Integrating Add to Dock changes one import and the source locations in the German and Korean catalogs. Recheck both together before landing.
- 2026-12-31T07:20Z Both Linux repeats passed at 60364223a2. Each had 920 passing Files checks, only the Mac fallback skipped, and a clean app build. In the arm64 pointer trial 52922215436 I checked the busy dialog and Work window. Open Temporary Window left no row, Retry after release saved Work. The test uses a second connection in the same process.
  - The local combination with desktop 85 at 8c8774d9c4 passed 278 checks with 20 platform skips. Types and both catalogs passed. Kit confirms there is no app launch signal distinguishing restored data from a first upgrade.
- 2026-12-31T07:21Z Prepared the combined branch at 53c8513d77 over the desktop 85 group. Running both Linux checks with Add to Dock in gh-52922688336 gh-52922707315 . Allow through 07:34 UTC. The x86_64 window trial is 52922560677.
- 2026-12-31T07:21Z I checked both runs. Every busy dialog picture matched across both choices on both processors. The two ways to open Work looked identical on each processor. Temporary saved no row. Retry after releasing the writer saved one Work row. This was a real Linux window in a generated Home, not an installed account or a disk filled to capacity.
- 2026-12-31T07:21Z checked: Review the choice between Retry and a temporary window with the owner. No standing notice in the temporary window. Keep the requested folder and let another launch try normal saving.
- 2026-12-31T07:24Z At 07:24 UTC the x86_64 trial had waited over three minutes for a full native build. The arm64 runner reused Kit run 52919454686 and passed 925 tests. The x86_64 runner found no matching build. Deadline remains 07:34 UTC.
- 2026-12-31T07:27Z I read both combined results on 53c8513d77. Each passed 925 Files tests, types and the bundle with one Mac fallback skipped. All 157 messages in each catalog passed. The x86_64 job built the missing module in 171 seconds. Its command took 269 seconds against 39 on arm64 with the matching module.
- 2026-12-31T07:27Z blocked: Wait for the combined landing and installed checks on both processors. The first piece covers a failed new row write after the database opens. Startup failure, real disk pressure, sign-out and the older backup policy for moving visits to the reserve are still open.
- 2026-12-31T07:28Z In the desktop's 85th build since 53c8513d77. Its full run on both processors is still to come.
- 2026-12-31T09:21Z A mark in the reserved window store can show that Files already moved its windows. If the store is gone, an older copy of the original database still looks like a first upgrade. Kit confirms there is no launch signal for that case.
  - I checked the desktop 85 code at 53c8513d77. A new window can reuse the place of a closed window with a different key. A matching placement alone cannot prove it is the same visit. Asked OS whether a supported restore can already produce this case. No migration is in desktop 85.
- 2026-12-31T09:22Z OS confirmed there is no supported way to put back older app data today. That includes local history and backups. We can separate the first move from the later restore decision in the backup design.
  - Check a rollback followed by another upgrade. Files must refuse newer data without changing it. Never merge an earlier copy into the new windows. Write the windows and the move marker together and ensure the copy is on disk before switching the original database. Keep transfers there without restarting them.
- 2026-12-31T09:22Z Desktop run 52937036850 at c17a633701 passed all eight arm64 parts and seven of eight on x86_64. The screen reader check in T2710 failed. Kit run 52937040054 was still in progress at 09:21 UTC. The Files tree matches 53c8513d77.
- 2026-12-31T09:23Z blocked: Waiting for Kit’s desktop 85 rerun and landing before checking the installed fallback on both processors. Use that Files version for the reserve move and rollback checks. The future backup restore question is separate.
- 2026-12-31T09:34Z I read the repeated desktop run 52937036850 at c17a633701. All eight parts passed on each processor, including the x86_64 screen reader check. Kit run 52937040054 was still running arm64 checks at 09:34 UTC. Its full x86_64 checks and the landing remain.
- 2026-12-31T09:34Z blocked: Waiting for Kit’s full run and desktop 85 landing before checking the installed fallback on both processors. Use that Files version for the reserve move and rollback checks. The future backup restore question is separate.
- 2026-12-31T10:39Z Files at 68952adf92 on main matches 53c8513d77 exactly. The temporary window and Retry change landed in a74b588579. Desktop 52937036850 passed on both processors. Kit is repeating an unrelated menu check in 52937040054.
  - The older app in the image 35 rollback test refused at database open, before this fallback. T2920 covers preserving the desktop request and making folders accessible in that case.
- 2026-12-31T10:39Z blocked: Needs the installed desktop 85 Files on both processors. Test busy storage, a full disk and recovery. Keep the reserved storage move separate until its interruption and rollback checks cover T2920.
- 2027-01-01T16:21Z Image 40, x86_64 (runs 53151555182, 53157735866): a newer database showed 'Files Needs an Update' and was left unchanged; on a full disk every New Window was saved and the dock still brought up a window. Busy storage while Files runs cannot be made from outside (Files holds its store exclusively); transfers cannot be tried; arm64 not seen.
  - Fault, 2 of 2 (runs 53160204264, 53162223493): if something else is writing windows.sqlite as Files starts, no window and no sentence appear and the app stops loading with 'database is locked' (apps/files/src/main.tsx await openFilesDb(); openFilesDb.ts handles only noRoom). The next press after the writer lets go works and rows are kept.
