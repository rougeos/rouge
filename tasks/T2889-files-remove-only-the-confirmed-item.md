---
id: T2889
title: Files — Remove only the confirmed item when emptying Trash
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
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
- 2026-12-31T12:34Z Fresh session takes over from the note: reading the faults job and the kit run, then the timings. Nothing lands.
- 2026-12-31T12:51Z Read the two runs.
  - Faults: 11 of 14 red; three were not seen by any check. Each got a check of its own; running again.
  - Kit run 52962671254 (arm64): one red, a test that left a folder behind for a later run to trip on. Test fixed; the failed job is rerun so that x86_64 follows.
  - On ext4 the ordinary tree takes about 2.9 times rm -r (btrfs about 2). Over the limit of 2: numbers go to the coordinator, the code is not changed.
- 2026-12-31T13:53Z Kit run 52962671254 is green on arm64 and x86_64, btrfs and ext4 volumes included.
  - All 14 faults put in on purpose are now red.
  - New check: a Trash copied to new numbers ends the old confirmation as changed. Running.
  - Ordinary tree against rm -r: about 2 times on btrfs, 3 on ext4. The code is left as it is until the coordinator says.
- 2026-12-31T14:08Z The account Trash's one-time move (every number new): the old confirmation ends as changed, nothing removed, on arm64 and x86_64 (check after_the_trash_was_copied_to_new_numbers_the_old_confirmation_ends_as_changed; red with the comparisons of the item's number taken out). Added to what the two outside readers are asked. Head e9d532b067, not landed.
- 2026-12-31T14:09Z The coordinator's choice on speed: the walk stays as it is. An ordinary tree of 100,000 files takes about twice as long as rm on btrfs, the volume of our homes (2 to 5 seconds in all on hosted machines), and about three times on ext4 (2 to 4 seconds).
  - The price is one comparison before each entry, so that nothing is removed that was not confirmed. The limit of 2 holds for btrfs, near enough; for ext4 it is 3.5.
  - The two outside readers have the new form of the design and its code now.
- 2026-12-31T14:21Z Both outside readings of e9d532b067 are in. Repairing the record's handling and the JavaScript control, each with a check seen red first.
- 2026-12-31T14:21Z Both outside readings of e9d532b067 are in. Neither found a way for the coming move of the Trash to make it remove the wrong item. Both found that a power cut can bring an item back without its record.
  - To repair: the item's removal is synced before its record goes, the record is looked at again before it goes, a mark is cut only where it is ours, two removals of one item wait for each other, and a long removal no longer stops when JavaScript collects its control.
  - What Linux gives no way to close is said in the page. The faults are repaired before anything uses it.
- 2026-12-31T14:21Z Correction to the last entry: the point about JavaScript collecting the control does not happen. Measured with a control that must be collected in the same run: the waiting call keeps ours. The other repairs stand.
- 2026-12-31T14:21Z The base's coordinator read the code of the one-time change of the home folder: no Trash is ever moved or copied, so an item cannot lose its record there. The page is to say that the item is gone for the person, not that its data has left the disk.
- 2026-12-31T15:27Z Repairs from the two readings are on the branch: the record goes last and only as confirmed, nothing of another's is cut from it, one removal of an item at a time.
  - 29 faults put in on purpose, all red (one needed its check changed).
  - Removal tests pass on arm64 and x86_64; package checks, clippy, interface and notices pass. kit/joint-87 is merged.
  - Measuring on a btrfs volume now; then a whole kit run.
- 2026-12-31T15:41Z Timed on a btrfs volume: the ordinary tree 2.1 to 2.2 times rm -r, 1,000 small items 0.7 s with the new sync against 0.07 s without. A folder still went on a volume with no room for a new file. The whole kit run 52992592009 is under way at the head, 1d06235362.
- 2026-12-31T16:18Z Kit run 52992592009: one red, files.new-window, a known fault of the base since repaired. Merged the newer kit/joint-87; the whole run 52998151039 is under way at 04a327431c.
- 2026-12-31T16:55Z Kit run 52998151039: arm64 green but menubar.run, a screenshot taken past the screen's edge in the menu bar's check, which this branch does not touch. The failed job is rerun.
- 2026-12-31T17:18Z The hand-started runs had not run the x86_64 test jobs, and a rerun stays red before 19:30 UTC for the menu bar check's own clock fault. The x86_64 checks of this branch run as a hosted job, gh-53007001533, at 04a327431c.
- 2026-12-31T17:31Z x86_64 at 04a327431c, hosted job gh-53007001533: removal tests (three times), all of kit-core, clippy, package tests, interface and notices pass. Still missing: one whole kit run with its x86_64 test jobs, after the menu bar check is repaired in kit/joint-87.
- 2026-12-31T17:34Z Read whole by the coordinator, accepted and joined into build 87 on the Mac (8112d33e80). Every point of the two outside readings is repaired or stands on the page of what it cannot promise; no third reading.
  - The time is accepted: an ordinary folder of 100,000 files takes about 3.3 s on btrfs, twice what rm -r takes, because each entry is compared with what was listed before it goes.
  - Left: the check of the volumes on x86_64, which build 87's last whole run brings; then Files' own part, Delete Immediately and Empty Trash.
- 2026-12-31T19:14Z No agent is at work on it: the library's part is finished and in build 87 (538424b461), whose last whole runs are going (kit 53018120466, with the check of the volumes on x86_64). Files' own part follows once the owner has chosen in T2938.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z done

## Result

On main with the desktop's 87th build (8c1d063d72), green on both processors.
The library removes only the item that the person confirmed, follows no link, crosses no volume and finishes later what a power cut broke off. Files' own commands follow the owner's choice in T2938.
