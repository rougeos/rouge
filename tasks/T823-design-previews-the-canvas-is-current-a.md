---
id: T823
title: Design previews: the canvas is current, a reload never blanks it, the record is true
status: done
owner: t135-draggable
area: kit
created: 2026-12-23
updated: 2026-12-23T18:08Z
---

## Goal

Open Preview in the Tasks app always opens the design round as it is.

Three faults seen in December's rounds:

- A round's branch without main's newer canvas opens an older canvas: the owner could not reach the edges of a zoomed page although main had the repair.
- After a hot reload the window can go blank until a file is touched again.
- The preview's record on disk still says open after the window was closed.

## Done when

- [x] A round that is behind main's canvas is said when it is posted, or the launcher uses main's canvas with the round's entries
- [x] A hot reload that throws shows the error in the window and draws again at the next save
- [x] The record follows the window's process

## Log

- 2026-12-23T15:53Z started
- 2026-12-23T15:53Z Started, as a design on paper only: what previews of windows need from the compositor, and what a program could learn from them. No code.
- 2026-12-23T15:53Z Correction: not started, and nothing was done here. I took this task for one about previews of windows, on a message that named its number, and marked it in progress before reading it. The board has no command to put a task back in the queue; the coordinator is told.
- 2026-12-23T15:54Z Started for real, on the coordinator's word: the three faults of Open Preview, on the branch kit/t823-previews.
  - The earlier correction no longer holds: this is the task that was meant.
  - The Tasks app and the canvas on the owner's Mac are not restarted tonight. The change is shown with its tests.
- 2026-12-23T15:54Z assigned: t135-draggable
- 2026-12-23T16:05Z The three faults of Open Preview are repaired on kit/t823-previews; the reload check on Linux is still running.
  - Blank window: a hook in a plain .ts file that gained a hook made its component throw. Such files are now signed for React's refresh. An error that nothing catches mounts the app again once, then shows the error until the next save. 4 of 4 unit tests, 3 of them fail without it.
  - Record: it says closed when the window's process ends, and a process number given to another program is never taken for the window. 4 of 4 tests with the real launcher; with main's launcher, the test shows it ending an unrelated program.
  - Older canvas: tools/task thread iteration refuses to post a round whose branch lacks changes of main's canvas, and gives the command that takes them. Read against the open rounds: T061, T372 and T430 are behind today. 57 of 57 tests of the tool.
- 2026-12-23T16:08Z Correction to the entry before: that the window shows the error is not yet seen in a picture. The Linux run gh-51375554340 passes, and the error's text is in the window's tree, but the picture kept was the one of the run with the repair taken out.
  - One new case of the reload check, a controller that gains a hook, also passed without the repair, so it proved nothing. It now looks for errors that the entry's boundary caught. Both are being run again.
- 2026-12-23T16:18Z Ready for the coordinator's review: kit/t823-previews at 956e0e06e, pushed.
  - The error view is seen in a picture: title, message, place in the code, and that the next save draws the app again (gh-51377555517).
  - The controller case now proves the repair: with it the component goes on, without it the component throws. The canvas's own hook, the same (gh-51378939804, arm64: the whole reload check passes).
  - On Linux as well: 102 of 102 plain tests of the renderer package, 57 of 57 of the task tool, the record's and the preview's 10 passed and 1 skipped, which is for the Mac and passes there.
  - Not done: a real preview window on the owner's Mac, x86_64, the full kit workflow.
- 2026-12-23T16:45Z Read whole by the coordinator at 956e0e06e: accepted for the next joint tree.
- 2026-12-23T16:45Z The coordinator has read 956e0e06e and accepts it for the next joint tree. The two sentences for the task board's spec are sent. Waiting for the commit of main to merge into the branch.
- 2026-12-23T16:55Z main at 829a6291c is merged into kit/t823-previews and pushed: b02764fe7. Two conflicts, both sides kept. The plain tests pass on the merged tree on the Mac; the reload check has not run on it, the joint tree's run does.
- 2026-12-23T18:02Z On main with tree A (171946f81), and a fault of it found there: the tool now refuses every open canvas round.
  - T858 changed the canvas together with the framework. Such a change comes only with a merge of main, and the command that the refusal prints would break a branch.
  - The coordinator and the agents of T061, T430 and T372 are told. The repair: only canvas commits that stand alone are asked for.
- 2026-12-23T18:04Z The repair is pushed for the coordinator to land: kit/t823-previews at b14d2f6e3. A round is held only for a canvas commit that it can take as a patch; one that needs a merge of main is told.
  - Of 40 open canvas rounds, 2 are held (T061 and T430, for the zoom's repair) and 38 may post. 57 of 57 tests of the tool, with the case that was missed.
- 2026-12-23T18:08Z checked: A round that is behind main's canvas is said when it is posted, or the launcher uses main's canvas with the round's entries
- 2026-12-23T18:08Z checked: A hot reload that throws shows the error in the window and draws again at the next save
- 2026-12-23T18:08Z checked: The record follows the window's process
- 2026-12-23T18:08Z done

## Result

On main in e803e3850. A preview is made from the canvas main has, or says that it is older. An error in a reload shows in the window and the next save draws again. The record follows the window's process.
