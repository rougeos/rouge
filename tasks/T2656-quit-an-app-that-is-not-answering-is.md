---
id: T2656
title: Quit: an app that is not answering is told apart from one that waits for the person
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T00:34Z
parent: T853
---

## Goal

When somebody quits an app that is not answering, the program that asked is told so, and Task Manager can say that and point to Force Quit.

Today it is told only that the app stayed, as for one that waits for the person to save. Task Manager then says "It may need you to save your work", which is wrong for an app that hangs. The desktop already knows which apps are not answering.

## Done when

- [x] The answer to Quit says for each app that stayed whether it is answering, for the disk's order and for Task Manager's
- [x] It says so again when that changes while the order stands
- [x] The framework gives it to an app, with a missing word read as not known

## Log

- 2026-12-29T20:48Z started
- 2026-12-29T20:51Z Built at 49904881d6 on kit/quit-not-answering: the kept word says `answers`, a hung copy is told within seconds and each change after it; per copy for Task Manager. Checks running: gh-52611242656 (arm64, with faults), gh-52611270181 (x86_64).
- 2026-12-29T21:45Z Green on both processors: closing 104 checks pixman, 97 gles, 0 failed (gh-52611242656 arm64, gh-52611270181 x86_64); kit-core 725, clippy clean.
  - Six faults put in on arm64 pixman, each red (2 to 10 checks). That run ends exit 1 only from the job script's last grep finding no error.
  - Not landed; not tried on an installed system. Task Manager's words are Apps' to draw (kit/docs/changes/2026-12-29-T2656.md).
- 2026-12-29T21:45Z checked: The answer to Quit says for each app that stayed whether it is answering, for the disk's order and for Task Manager's
- 2026-12-29T21:45Z checked: It says so again when that changes while the order stands
- 2026-12-29T21:45Z checked: The framework gives it to an app, with a missing word read as not known
- 2026-12-29T21:45Z Read by the coordinator and accepted for the 77th (kit/quit-not-answering, e19f9b9f9e). Task Manager's words for it come from the Apps area and land in the same build.
- 2026-12-29T23:02Z Apps saw it work on a test image with the early 77 build (arm64): after a group's Quit the copy that answers closed, and after 3 s Task Manager said that the other one is not responding and that Force Quit is there. The warning went when that copy ended.
- 2026-12-29T23:40Z In the desktop's 77th build (7e3426ed22 on kit/joint-77), whose final runs are going.
- 2026-12-29T23:59Z Apps tried it with the 77th: the copy that answers closed, the other was named after 3 s. One thing left for Task Manager: the row that stays loses its selection, so Force Quit is dimmed while the sentence points to it. Proposed to Apps: that row stays selected.
- 2026-12-30T00:08Z The row that stays is selected still, so Force Quit is ready: Apps' 80e415679d, read and joined into kit/joint-78.
- 2026-12-30T00:34Z done

## Result

After Quit, each copy of an app that stays is told apart: one that asks something is left to it, and one that does not answer is named after 3 seconds, with Force Quit beside it. On main with the desktop's 77th (904a450a45), and tried by Apps on a test image.

That Force Quit is ready without another click comes with the 78th (T2544).
