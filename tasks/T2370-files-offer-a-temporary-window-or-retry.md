---
id: T2370
title: Files — Offer a temporary window or Retry when window storage fails
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-31T07:07Z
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

- [ ] Review the choice between Retry and a temporary window with the owner. No standing notice in the temporary window. Keep the requested folder and let another launch try normal saving.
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
