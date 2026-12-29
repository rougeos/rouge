---
id: T2479
title: A full disk never costs the old file: room kept back in a person's folder, and a warning before it is full
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T19:34Z
parent: T178
---

## Goal

Tried on our image on 2026-12-28: with the disk full to its end, one of the usual ways in which programs save leaves an empty file. The program is told that saving failed, and the old text is gone.

It comes from GLib, a library that many Linux programs use. Its newest source has the repair; no release has it yet. Programs that save by another of its calls keep the old file. Which apps are touched is not known. None of our own programs uses that call.

An app from a store brings its own copy of the library, so a repair in our image alone would not reach it.

- **Ours to do:** the disk should not become full to its end. Some room is kept back that a person's programs cannot use up, and the person is told before it gets that far.
- **External disks:** on a stick with the NTFS format and no room left at all, 3 to 14 of 200 saves lost the old file. With 4 KB of room none did. FAT and exFAT lost none.

Nothing that is in use today is known to have lost a file.

## Done when

- [ ] A person is told in time that their disk is nearly full, in our own words, with the way to Settings' page on disk space
- [ ] In a person's folder on our image a save keeps the old file where a copy fills the disk and stops when it is refused, also with the ways of saving that lost it before; seen red without the change. (A spare handed over at the last moment was built and measured on 2026-12-29 and does not keep this: see the log. It waits for GLib's repair, the last item, or for a better idea.)
- [x] The same question is answered for external disks: what Files does before it replaces a file on a volume with no room left
- [x] GLib's release with the repair is in our base and in the runtime that apps use, or a note says when it is expected

## Log

- 2026-12-28T21:10Z The warning exists already: the desktop says that disk space is low under 10 GiB, and that the disk is almost full under 2 GiB, which stays on the screen (T1781). On the test PC the numbers it needs are whole.
  - Left: the room that is kept back at the very end, which must not count as free in that report.
  - The desktop's library looks for room before it replaces a file on a stick with NTFS (T2468).
- 2026-12-28T21:10Z checked: A person is told in time that their disk is nearly full, in our own words, with the way to Settings' page on disk space
- 2026-12-28T21:11Z unchecked: A person is told in time that their disk is nearly full, in our own words, with the way to Settings' page on disk space
- 2026-12-28T21:11Z Unticked again: the warning is there, but it does not lead to a page on disk space yet. That page and its link are T802's; the item is done with them.
- 2026-12-28T21:12Z Looked at what could keep the last room back.
  - Measured: a person's folder has no room that only the system can use. When it is full, a save is refused to everybody.
  - A limit inside the folder would only move the edge: a save that fails at the limit empties the file just the same.
  - The computer's own reserve lies outside the folder (4 GiB, an eighth of a disk under 32 GiB), and the account service can make an open folder larger from it. Proposal: under about 200 MB it gives one piece, once, and the person is told.
  - Against it: updates count on that reserve, and a fast copy can still fill the folder between two looks (every 5 seconds). To be weighed on a short page before any code.
- 2026-12-28T22:24Z started
- 2026-12-28T22:24Z A design page is with the coordinator, no code yet: some 100 MB of each open folder's own share are kept back and handed over once when the folder is nearly full, and the person is told.
  - It shortens the time in which a save can be refused; it does not promise that no save ever loses the old file. The page says what stays open.
- 2026-12-28T22:25Z The design page is agreed as a first step. A trial in a virtual machine comes before any code, and decides whether it is built.
  - The room comes from each folder's own share. A sign-in takes no more from the computer's reserve than today.
  - First, as a small piece of its own: a folder that is nearly full gets the last free room of the disk too. Today small amounts are not handed out.
- 2026-12-28T23:04Z A full folder now gets whatever is free above the reserve, however little (branch base/full-folder, one commit, not pushed: the coordinator reads it first).
  - In a test on a real file system a full folder had 901 MiB free above the reserve beside it. Before the change it was given none of it, after it all of it, and a new 512 MiB file could be written.
  - All 360 unit tests pass, also as the image's build runs them. The checks of the sources pass.
- 2026-12-28T23:10Z Left as it was for now, and written into spec 26: with two people signed in, a full folder gets nothing of what the other has free while the amounts are under 0.5 % of the disk. The other may then have up to about 2 GiB free.
  - No save fails for it that did not fail before.
- 2026-12-28T23:21Z The outside reading of the rule for a full folder found that it can move the same space round again and again, with nobody writing: with three or more people, or two, one of them with a folder at its largest size.
  - Checked with a small model, and true. Nothing of it is on main.
  - The rule becomes a step of its own after the ordinary moves, with a limit so that nothing it gives is taken back, and with a test that repeats the plan on its own result.
- 2026-12-28T23:51Z The rule for a full folder has a second form, on its own branch: the last room is shared out after a pass's ordinary moves, and no folder gets more than its share, so the two rules do not undo each other.
  - Checked on it: 411 unit tests plain and without names, 14 tests on real file systems. The new ones fail with the first form.
  - It waits for the coordinator and one more outside reading.
- 2026-12-28T23:51Z The trial of the 96 MiB of last room, on a full folder with a program that saves all the time, 60 seconds a round:
  - A copy that stops when it is refused: without the room 38, 89 and 55 files lost their content; with it none, in three rounds.
  - A copy that goes on: the room changes nothing (448 to 502 files without, 440 to 517 with).
  - A copy of very many tiny files: new files are refused for 39 to 57 seconds while about 580 MiB read as free, so the figure a person sees is wrong there. No file lost its content.
  - The room is there within 0.36 seconds of the first refusal.
- 2026-12-28T23:51Z Correction to the trial: the room came within 0.40 seconds of the first refusal, not 0.36. That slowest one was beside the copy that goes on; with the copy that stops it was 0.35.
- 2026-12-28T23:52Z reworded item 2 of 'Done when'; it was: In a person's folder on our image a save either goes through or leaves the old file as it was, also with the ways of saving that lost it before; seen red without the change
- 2026-12-28T23:52Z The trial of the room kept back is done, on our image: 96 MiB, 60 seconds of saves a round.
  - Where the copy stops when it is refused, 38, 89 and 55 files were hurt without the room and none in three rounds with it.
  - Where the copy goes on, about as many were hurt with the room (440 to 517) as without it (448 to 502).
  - So it is built for the first case, and the second item now says what it does not cover.
- 2026-12-28T23:52Z The last room of 96 MiB is being built: set aside for each signed-in person, handed over once when their folder is full. First the design of when it is set aside again, and how soon the service notices.
- 2026-12-29T00:05Z The rule for the last room is read by both outside readers in its second form. It no longer goes to and fro. Review points are being repaired; the room kept back is built on top of it.
- 2026-12-29T01:05Z The repairs of the rule that shares out the last room are read and accepted: one look for both rules, and a growth that fails is tried again after ten seconds, then less and less often.
  - The spare room for a full folder is changed: it is handed over when the folder is really full, because a slow copy took it otherwise. It protects what is saved after that moment.
- 2026-12-29T01:16Z The spare for a full folder goes on as it is built. In the four rounds so far with a fast copy beside it, none of 100 saves a second was lost once the spare was there, 0.1 to 0.6 seconds after the first refusal.
  - Still to come: the rounds with a slow and a retrying copy, and what it costs at rest.
- 2026-12-29T01:32Z The spare room for a full folder is tried on our image with the account service itself, a hundred saves a second beside one large copy.
  - Handed over when 128 MiB were left, a slow copy took it too, and 89 files were lost. Handed over when nothing was free, it once came a quarter of a second before the copy was refused, and 11 files were lost.
  - Now the service first asks for a little room itself and waits until that is refused: whoever asked before it has then been refused too. In eight short rounds, four of them on a disk slowed to 100 MB/s, it came 0.13 to 0.48 seconds after the refusal, and nothing saved after it was lost.
  - In that gap a save can still lose its file: 20 did, in two of the eight rounds.
  - Longer rounds are running: a slow copy, a fast one, one that tries again, and saves at a person's pace. Nothing is pushed.
- 2026-12-29T01:37Z The repairs of the last-room rule (40effe82d2, not pushed yet): the whole unit suite is green, 414 passed, 0 failed, 98 root tests left out, in 194 s with its files in memory. The sources check on the same commit: 37 passed, 0 failed, 4 not run on a Mac.
- 2026-12-29T01:38Z The rule for a full folder is finished and pushed: a folder that runs out gets the room that is left on the disk, in equal parts with the others that run out. The whole unit suite is green, 414 tests; the 98 tests that need a real disk run on hosted machines now.
  - The room kept back for the last moment is still being measured. What the first figures say: between the first refusal and the moment that room arrives, 0.1 to 0.5 seconds, a file that is saved can still be lost on a slow disk.
- 2026-12-29T01:40Z The spare: stopped, as agreed for this case. In one of nine rounds with a slow copy (30 MiB a second, which pauses 0.13 s between its writes) the spare was handed over 3.5 s before the copy was refused, the copy took it, and 50 of 1640 files saved after that were lost, as they are without a spare.
  - The cause: a copy that pauses while the last 2 MiB are not quite used looks the same as one that was refused. 144 KiB were free then; after real refusals 20 to 258 KiB are.
  - The other rounds go on, so that the table is whole. Nothing of the spare is committed.
- 2026-12-29T01:40Z Correction of the entry before: it was one of five rounds with a slow copy, not one of nine. The eight short rounds of before were all with a fast copy.
- 2026-12-29T01:42Z reworded item 2 of 'Done when'; it was: In a person's folder on our image a save keeps the old file where a copy fills the disk and stops when it is refused, also with the ways of saving that lost it before; seen red without the change. (Where a copy goes on after it is refused, no room kept back helps: that waits for GLib's repair, the last item.)
- 2026-12-29T01:42Z The spare for the last moment is given up, not only for the next image. From outside, a copy that pauses looks the same as one that was refused, so the spare can come too early, and then the copy takes it.
  - Waiting longer only moves the fault to a copy that pauses longer.
  - What stays: the warning under 10 GB and under 2 GB, and the finished rule that a full folder gets whatever room is left on the disk.
  - New, and asked of the Files app: a copy that cannot fit is not begun. That is the most likely way in which a disk fills up.
- 2026-12-29T01:59Z The tests of the finished rule on real file systems are green on hosted machines (run 52426617711, commit 40effe82d2, all three parts). The rule waits for the twenty-fourth joint branch.
- 2026-12-29T01:59Z The room kept back for the last moment is given up. In 17 of 18 rounds it kept every file that was saved after it was handed over; in one a slow copy took it.
  - Spec 26 says what was tried and why it cannot keep its promise: from outside, a copy that pauses looks like one that was refused. That is one commit of words, not pushed yet.
  - The answer today is the desktop's warning under 10 GiB and under 2 GiB. The rule that gives a full folder the disk's last room stays, and its root tests are green (run 52426617711).
- 2026-12-29T02:00Z Spec 26 says what was tried and why it was left out: in 17 of 18 rounds no save after the spare arrived lost its file, in one the copy took it. The rounds with a copy that tries again gave no figure, and one save a second was never tried.
  - Pushed with the rule on base/full-folder, for the twenty-fourth.
- 2026-12-29T08:51Z checked: The same question is answered for external disks: what Files does before it replaces a file on a volume with no room left
- 2026-12-29T19:22Z The note on GLib's repair is in os/docs/upstream.md (base/papers 6aabb7ea92): first released in 2.91.1, a development release; no stable release has it yet; our base and the apps' Platform 26.08 get it only by a backport, else with the next freedesktop-sdk.
- 2026-12-29T19:34Z Coordinator: the upstream list on main says where the repair stands: only in GLib's development release 2.91.1.
- 2026-12-29T19:34Z checked: GLib's release with the repair is in our base and in the runtime that apps use, or a note says when it is expected
