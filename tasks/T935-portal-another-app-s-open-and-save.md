---
id: T935
title: Portal: another app's open and save dialogs are ours, shown by Files
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-23
updated: 2026-12-23T18:42Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

An app that asks to open or save a file gets our dialog, whichever toolkit it is made with (D509, D521; the owner, 2026-12-23, on T692).

The app asks the desktop portal. Our backend takes the request (org.freedesktop.impl.portal.FileChooser) and hands it to Files, whose own process shows the dialog. The backend waits, gives the answer back, and says so when Files does not answer.

First a design page and no code: what passes between the backend and Files, who may ask, how the dialog is tied to the asking window, what happens when Files stalls or ends (D504: an error, not silence), a request that is closed, and what a sandboxed app is told of a file's place. Apps designs the dialog itself and reads the page first.

## Choice

When a program asks for a file, our own window opens and you choose. Two things about it need your word.

**A. A program asks for a folder, and you pick one.** May it then read and save everything inside, as it may with a single file you pick? A photo editor would ask this for your photo folder. My recommendation is yes, with one limit: your whole home folder cannot be picked this way.

**B. The window cannot open, because Files hangs or crashed.** You decided that the program gets an error, so that it can explain. We have now read how the programs' own toolkits handle it: GTK 3, GTK 4, Qt 6 and Firefox all treat that error as if you had pressed Cancel. So you would press Attach, and nothing would say why. My recommendation is that the desktop says it itself, in one short notice: Firefox asked for a file, but Files is not responding. Try again.

1. Yes to both
2. A yes, but no notice
3. The notice yes, but a picked folder can only be read
4. Not yet: I will say more in the thread

Lean: 1

## Done when

- [ ] A design page in desktop/portal/docs, read by Apps, by the coordinator, then by both outside readers
- [ ] The backend's half, with a stand-in for Files: open one, open several, open a folder, save, save several; canceled, closed, and a Files that stalls or ends
- [ ] With the real Files: a GTK app, a Qt app, Firefox and a sandboxed app open and save a file, on the image
- [ ] Both outside readers on the code before it merges

## Log

- 2026-12-23T17:19Z started: Reading. The design in kit/docs/proposals/file-dialogs.md (T625, step 2) answers most of the page's questions and holds the owner's rulings. - The page builds on it: the exact messages between the service and Files, the checks on each side, and what an app is told of a file's place, read in the source of the portal's front end.
- 2026-12-23T17:26Z The design page is written and out for reading: desktop/portal/docs/file-dialogs.md, branch kit/t935-file-dialogs, 93bfbde93. Nothing is built.
  - It holds the messages between the service and Files with their limits, who may ask, how a chosen file is handed over, the life of a request, what the app learns, the threats and the checks. It builds on T625's page.
  - Found while reading: GTK 3, GTK 4, Qt 6 and Firefox treat the portal's error exactly as a cancel. So when Files fails, the asking app says nothing (D504 asks for an error, not silence). A question for the owner, with the coordinator.
  - A second question for the owner: what an app may do with a folder a person picks for it (left open by D239).
  - With Apps, the kit coordinator and T625's agent for reading; both outside readers after them.
- 2026-12-23T17:29Z asked: When a program asks for a file, our own window opens and you choose. Two things about it need your word. **A. A program asks for a folder, and you pick one.** May it then read and save everything inside, as it may with a single file you pick? A photo editor would ask this for your photo folder. My recommendation is yes, with one limit: your whole home folder cannot be picked this way. **B. The window cannot open, because Files hangs or crashed.** You decided that the program gets an error, so that it can explain. We have now read how the programs' own toolkits handle it: GTK 3, GTK 4, Qt 6 and Firefox all treat that error as if you had pressed Cancel. So you would press Attach, and nothing would say why. My recommendation is that the desktop says it itself, in one short notice: Firefox asked for a file, but Files is not responding. Try again. (1: Yes to both; 2: A yes, but no notice; 3: The notice yes, but a picked folder can only be read; 4: Not yet: I will say more in the thread)
- 2026-12-23T17:32Z The page has the points of its three readings (Apps, the kit coordinator, T625's agent): 72a0a39a9 on kit/t935-file-dialogs.
  - Changed most: Files is started first and each message goes to that one connection. What Files serves is said once, filters as a word of their own, and the rest is refused before any dialog.
  - An item's identity is taken when it is selected, and compared before the dialog closes. A link is never handed over. One disk that does not answer takes one thread, not all.
  - T625's page keeps the types for Files' code; four small points there are to follow this page.
  - The outside readers' prompt is written, with nothing in it that names the project. The coordinator starts the readers.
  - Nothing is built or tried.
- 2026-12-23T17:47Z Both outside readings are answered (37 points) and worked into the page in one go: cfb3ed458 on kit/t935-file-dialogs. Nothing is built or tried.
  - One point was refused: the portal opens a file for reading only, so its test for writing cannot differ from ours.
  - Off at first: folders (the owner's question) and several names to save (the portal can lose which answer belongs to which name).
  - New rules: nothing confirms in a dialog's first 500 ms; the whole place of a save is shown; what has changed is never part of a choice; an app that asks too often is refused; a message is measured before it is kept.
  - Two of my own statements were wrong and are corrected: our bus carries 16 descriptors in a message, not 253, and an id does not prove which choice an answer holds.
  - To try on the image before the unit is changed: what the service sees through a folder that Files has opened.
  - Waits for the kit coordinator and Apps to accept the page. Then the service's half, with a stand-in for Files.
- 2026-12-23T17:49Z Apps has accepted the page for the service's half with a stand-in for Files. One point of theirs is in: before a deadline ends a request, the service asks once more (725cc802a). Waits for the kit coordinator's word to start.
- 2026-12-23T17:56Z The kit coordinator accepted the page too (725cc802a). Started: the service's half in desktop/portal, with a stand-in for Files.
- 2026-12-23T18:12Z The service's half is written and in its first hosted run:
  - desktop/portal/src/bus.rs, dialogs.rs and dialogs/: the measured reading from the bus, the requests' life, the look at the disk.
  - desktop/portal/test/dialogs.py: a stand-in for Files, 13 steps side by side. Still to write: dead disks.
- 2026-12-23T18:20Z The framework's half (serveFileRequests, pinChoice) is written on kit/t625-default-apps and compiles for the first time in a hosted job. Next: its checks on a bus of the test's own, faults put in, the README.
- 2026-12-23T18:28Z The service's half passes its checks with a stand-in for Files:
  - 38 unit tests; 14 steps side by side in 135 s, the real front end (1.22.2) and disks that stop answering among them.
  - A flood of messages: 10 MB at most instead of 259, for a message past 512 KB is no longer kept.
  - A page's rule was missing: a Files that said it is ending and stays is asked again after 5 s.
  - Under way: the deliberate breaks, and both checks on x86_64.
- 2026-12-23T18:42Z The framework's half, on kit/t625-default-apps at cc8830531; its checks and 48 deliberate faults run now, on hosted arm64 machines.
  - First full pass, at 83b310928: the core (314 tests), the bus's own and the real app's check passed. Three of the package's twelve new tests failed, all three by mistakes in the tests.
  - The faults of that pass were all caught, but four of them only by tests that failed anyway. The script now refuses to begin unless everything passes whole.
  - Repaired since: a normal end no longer aborts the request's signal (found by the apps side's trial, T966). pinChoice waits while the look gets on: 5 s with nothing done, 30 s in all, as the page has it now.
  - Next: one trial of the real service against this real half, then both heads to the outside readers.
- 2026-12-23T18:42Z Correction: the faults running at cc8830531 are 52, not 48 (36 in the core, 11 in the package, 5 on the bus).
