---
id: T2919
title: Databases: an app of an older image opens what a newer one has written
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T19:30Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

The computer can go back to its previous version: the person picks it at the start menu, or it does so by itself after a failed start. Every app of the image then goes back too, and meets files that a newer one has opened.

Today an app refuses such a file and says that it must be updated. Nothing is erased, but nobody can follow that advice there, since the update is what they just left. It was found with Notes (T496) and holds for Files, Settings and the desktop's own files as well.

From the OS coordinator, 2026-12-31:

- A change that only adds something does not lock older versions out.
- A change that really breaks older ones comes in two steps: one image that reads the new form and still writes the old, and a later one that writes it.
- What is refused all the same is said in words that fit going back, with the kept copy to read beside it, and nothing erased.

It is needed before the first apps with real data are on the owner's laptop as the daily machine. It holds no image up.

## Choice

After going back to an earlier version of the system, is it enough to read an older copy of your notes, or do you want to go on writing in it?

When this happens: an update brings new versions of the system and of its apps, Notes included. If you do not like the update, you can choose the version before it when the computer starts. Your notes themselves do not go back: they stay as they are.

Nearly always the older Notes app can open them, and nothing is different. Rarely, an update has to change how notes are stored, and then the older app cannot read them. For that case the computer keeps a copy of your notes from just before the change.

What you wrote after the change is not in that copy. It is not lost: it stays on the computer, and Notes shows it again after you update.

The question is what you can do with the copy while you are on the older version. The answer would also hold for Files and for later apps like Mail.

1. Read only. You can read the copy and copy text out of it, but not change it. Your real notes stay the only ones that you write in.
2. Read and write. You can go on working in the copy. After you update again there are two sets of notes, and you would have to bring them together by hand.

Lean: 1

## Done when

- [x] A page says which changes of a database an older version of an app can live with, how each is made, and how that is told, agreed with the OS and apps coordinators
- [ ] The shared database code lets an app add a table or a column without older versions refusing the file, shown by opening one file with the version before and after, back and forth
- [ ] Where an older app must refuse, its words fit somebody who went back, and it can show the kept copy, to read only
- [ ] A check fails when an app of the image breaks the rule against the version in the last image

## Log

- 2026-12-31T09:58Z assigned: t2919-older-apps
- 2026-12-31T09:59Z Settled by the lead coordinator, 2026-12-31: a change that only adds something, shown to work in both directions, makes no kept copy and replaces none. The copy of D282 is for changes that an older version cannot read. Notes keeps its version for the reading places.
- 2026-12-31T10:02Z started
- 2026-12-31T10:02Z The page is written for the OS and apps coordinators: kit/docs/proposals/databases-going-back.md, on kit/t2919-older-apps. Not agreed yet.
  - No file was found that loses data going back from image 35 or 36. Both build their apps from one commit.
  - Tried with the images' own code: Files 34 refuses a file Files 35 opened; writing 7 back makes Files 35 fail on a column that is already there; the desktop of these images shows nothing from a file with one column more, so only a new table is safe there.
- 2026-12-31T10:02Z The page is written (kit/docs/proposals/databases-going-back.md, on kit/t2919-older-apps) and is with the OS and apps coordinators.
  - An app of an older version opens a newer file whenever a change only added something and both versions can work on it in turn.
  - Going back from image 35 to 34, only Files refuses. Nothing is lost.
  - Found on the way: the desktop itself cannot read its own file once a column is added to it. That is repaired first.
- 2026-12-31T10:03Z checked: A page says which changes of a database an older version of an app can live with, how each is made, and how that is told, agreed with the OS and apps coordinators
- 2026-12-31T10:04Z asked: After going back to an earlier version of the system, is it enough to read an older copy of your notes, or do you want to go on writing in it? When this happens: an update brings new versions of the system and of its apps, Notes included. If you do not like the update, you can choose the version before it when the computer starts. Your notes themselves do not go back: they stay as they are. Nearly always the older Notes app can open them, and nothing is different. Rarely, an update has to change how notes are stored, and then the older app cannot read them. For that case the computer keeps a copy of your notes from just before the change. What you wrote after the change is not in that copy. It is not lost: it stays on the computer, and Notes shows it again after you update. The question is what you can do with the copy while you are on the older version. The answer would also hold for Files and for later apps like Mail. (1: Read only. You can read the copy and copy text out of it, but not change it. Your real notes stay the only ones that you write in.; 2: Read and write. You can go on working in the copy. After you update again there are two sets of notes, and you would have to bring them together by hand.)
- 2026-12-31T10:09Z The desktop's store now lives with columns it does not know (kit/t2919-older-apps at 8214a21419): it reads and writes by name, adds a column its file lacks, and leaves a file it could not write a row into, with the column named in the log.
  - Store tests 41 of 41 on a hosted arm64 runner; 8 of the new ones are red with the old store. The whole kit run on both processors is started for the dock's and the bar's parts.
  - Reading the dock's settings before the first frame now takes about 0.2 ms more on a Mac (0.15 to 0.33 ms).
- 2026-12-31T10:13Z The page takes the OS and apps coordinators' points and is marked agreed; D282's record has the clarifying line (966e1b794b).
  - The helper is built (d91c791ecc): LiveDb.open takes an app's steps. The kept copy is replaced only after the change went through, and notes when it was made. Unit tests on a hosted arm64 runner: live-query 131 of 131 with six new cases, one with a step that fails half way; types pass. No app uses it yet. Waiting for the run of the store's commit on both processors.
- 2026-12-31T10:36Z Lost window after going back and forward: reproduced with the smallest repeat (a window that only refuses its launch).
  - An app that cannot use what it keeps answers the desktop's offer as usual, so the desktop drops the windows it offered and records only the refusing window; the next start is offered nothing.
  - Repair pushed on kit/t2919-older-apps (629cf97fe5): the kit remembers refused windows in the app's data folder for 30 days (64 at most) and offers them again. Unit test and clippy pass; the behaviour check with a compositor is running.
- 2026-12-31T10:49Z Window repair checked on a hosted arm64 runner at 629cf97fe5: unit test, clippy, restore and window-names behaviour checks all pass, restore.refused included (it failed before the change).
  - Still waiting for the full kit run of the desktop-store commits.
- 2026-12-31T11:23Z Full kit run 52945426795 at 8214a21419 (the desktop-store commits) is green on arm64, x86_64 and macOS, the dock's and bar's parts included.
  - The later commits (the helper, the refused windows) are not covered by a full run: they were checked by hosted runs of their own. The head is 629cf97fe5.
- 2026-12-31T11:27Z Read by the coordinator and joined to the 86th build: the desktop's store, the steps for an app's database, and refused windows kept for 30 days. Left: the build's whole runs, and the owner's answer on the older copy of notes.
- 2026-12-31T11:50Z assigned: kit-coordinator
- 2026-12-31T11:50Z The work is finished and joined with the other pieces of the next desktop build (86). It waits for that build's full runs and its landing; no agent is at work on it.
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: the check of an app of an older image against a newer one's file.
- 2026-12-31T22:31Z priority: high
- 2027-01-01T19:30Z priority: cleared
