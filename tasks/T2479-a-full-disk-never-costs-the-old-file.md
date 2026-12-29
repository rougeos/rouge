---
id: T2479
title: A full disk never costs the old file: room kept back in a person's folder, and a warning before it is full
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T01:05Z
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
- [ ] In a person's folder on our image a save keeps the old file where a copy fills the disk and stops when it is refused, also with the ways of saving that lost it before; seen red without the change. (Where a copy goes on after it is refused, no room kept back helps: that waits for GLib's repair, the last item.)
- [ ] The same question is answered for external disks: what Files does before it replaces a file on a volume with no room left
- [ ] GLib's release with the repair is in our base and in the runtime that apps use, or a note says when it is expected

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
