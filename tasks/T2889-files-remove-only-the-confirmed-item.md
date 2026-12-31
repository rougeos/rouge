---
id: T2889
title: Files — Remove only the confirmed item when emptying Trash
status: in-progress
owner: t2889-trash-remove
area: kit
created: 2026-12-31
updated: 2026-12-31T12:30Z
parent: T2885
---

## Goal

Files can move a Home item to Trash and put it back. Kit does not currently expose an operation for removing the exact item previously shown for confirmation. This blocks Empty Trash in Files and the dock (T2885, T2884).

For example, a second Files window can put an item back while a confirmation is open. An unrelated item with the same name must remain untouched. Check what the file library can guarantee for a folder and its entries too.

Start with a review of what is needed and tell Apps the supported scope. Use generated items only. Any permanent action in the app waits for the design and the owner’s choice.

## Done when

- [x] Agree with Apps on the smallest operation that can remove a confirmed Trash item without following a link, crossing volumes or taking a replacement.
- [x] Check success and refusal with generated files and folders on both Linux architectures. Report partial work and preserve anything that was not confirmed.

## Log

- 2026-12-31T07:38Z assigned: t2889-trash-remove
- 2026-12-31T07:41Z started
- 2026-12-31T07:41Z Read the task and the file operations. Plan: one call per confirmed item. The item is first moved aside inside the same Trash, checked there, and only then removed. Writing the design; nothing in it looks like the owner's to decide.
- 2026-12-31T07:47Z Apps and Kit agreed the form: each item and its record confirmed by identity; a folder is listed once after it is moved aside, and only what is listed is removed; what survives goes back to files. After a crash a recovery call moves it back and removes nothing. Design: kit/docs/proposals/trash-removal.md. Core and checks written (a188cad906); first hosted run now.
- 2026-12-31T08:15Z Core checks green on hosted arm64 and x86_64 but one, whose own set-up made a folder deeper than the runner allows; put right. Package checks and faults on purpose running; the full kit run on the branch is started (52929259357), with btrfs, ext4 and mounts inside.
- 2026-12-31T08:42Z btrfs and ext4 on the kit run are green, with a folder and a file mounted inside the item (run 52929259357, fs-volumes 22 passed). Its one red was the interface list, now written; a new full run (52933332001) and the faults on purpose are running.
- 2026-12-31T09:06Z Done on kit/t2889-trash-remove at ba192ba162. removeFromTrash and recoverTrashRemovals, as agreed with Apps.
  - Green: arm64 volumes step on btrfs and ext4, mounts inside included (run 52933332001); x86_64 file operations 163, package 94, clippy (job gh-52935397955).
  - Each of 11 faults put in on purpose turns a check red (job gh-52933380081).
  - The kit run is red in unit-first only on a type error in kit/packages/web/test/app/webGestures.tsx, which this branch does not touch; so its x86_64 jobs did not run.
  - Not landed. For the coordinator to review.
- 2026-12-31T09:06Z checked: Agree with Apps on the smallest operation that can remove a confirmed Trash item without following a link, crossing volumes or taking a replacement.
- 2026-12-31T09:06Z checked: Check success and refusal with generated files and folders on both Linux architectures. Report partial work and preserve anything that was not confirmed.
- 2026-12-31T09:15Z Read whole by the coordinator: ba192ba162. The structure is right. Before it joins: files with a change time in the future (from a computer whose clock was wrong once) must be removable too, the time for 100,000 files is measured, and one case of the recovery after a crash is made exact. Then two outside readings, since it deletes for good.
- 2026-12-31T09:29Z Coordinator's three points done on the branch: files from a clock that was ahead now go; a recovered item never takes another item's record; timed beside rm -r on ext4 (1.2 to 3.1 times). btrfs timing runs in kit run 52939810526 with a temporary step, to be reverted.
- 2026-12-31T10:08Z Timed beside rm -r on arm64 volumes of their own (run 52942090143): 100,000 files 1.7 to 2.9 times on ext4 and btrfs; 1,000 levels deep 4.5 to 4.8 times but 0.35 s in all. x86_64 volumes follow in the same run. The temporary measuring step is taken out again. Text for the two outside readers is in the worktree's build/t2889-outside/.
- 2026-12-31T11:25Z Full kit run 52942090143 (at f6bdc64589) passed on arm64 and x86_64, after one rerun of a failed memory check in behaviour-2 (arm64) that passed the second time. Volumes step green on btrfs and ext4 on both; x86_64 timings 1.5 to 2.8 times rm -r. Head f4df7f7e2d differs only by the removed measuring step. Waiting for the coordinator and the two outside readers.
- 2026-12-31T11:27Z The full checks pass on both processors (52942090143). Two outside readers now look for any way a file could be lost that should have stayed.
- 2026-12-31T11:34Z The first outside reading says that this must not land yet. It names ways in which a file added during a removal could go too, and in which an item could come back with another item's origin and date, or not come back after a crash.
  - Several have one cause, so the design is changed first, on its page, and read before any code. A second reading is still running.
  - Nothing of this is in any image. Files must not offer permanent removal before it is done.
- 2026-12-31T11:35Z The second outside reading names the same main faults as the first, found on its own. Both go into the new design; each case becomes a test.
- 2026-12-31T11:46Z Two outside readings say the branch must not land; their main findings are confirmed by checks that fail on today's code. A new design (the item is removed where it is, never moved) is on the branch at 7f34807dd4, page only, waiting for the coordinator. No code changed.
- 2026-12-31T11:47Z New design, read and accepted: the item is not moved aside any more. It is removed where it lies, and its record stays until the last of it is gone. So a crash leaves an item that the Trash still shows, and nothing has to be recovered at the next start.
  - 14 of the cases named by the readers were made to happen in tests first.
  - A full disk must not keep the Trash from being emptied: the note that a folder is partly gone is written where it can be, and never stops the removal.
  - Next: the code, its measurements against `rm -r`, and a last reading by both outside readers.
- 2026-12-31T12:30Z Rebuilt so that the item is removed where it lies (branch head 1792bedefa, not landed). Own checks and package checks green on hosted runners. Waiting: kit run 52962671254 (btrfs, full volume, timings) and a job that puts faults in; then the two outside readers. A fresh session takes over.
