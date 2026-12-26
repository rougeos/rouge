---
id: T548
title: Input: the mouse's back and forward buttons, and a sideways swipe, as the Back and Forward commands
status: done
owner: t369-scroll
area: kit
created: 2026-12-22
updated: 2026-12-23T20:08Z
---

## Goal

Found in the header navigation round (T545, 2026-12-22): an app cannot know that the person pressed the mouse's back or forward button, or swiped sideways with two fingers on a touchpad. Press and track events carry no button, and nothing in the protocol carries either.

So going back without the pointer is Command-[ and Command-] only.

Wanted: both reach an app as the standard Back and Forward commands, on our desktop and on macOS, so that an app declares the command once and gets the key, the button and the swipe.

The swipe is decided with the touchpad work (T271, T479): which gesture, and how it tells a sideways scroll from going back.

## Done when

- [x] The mouse's back and forward buttons run the app's Back and Forward commands, with a check on Linux and macOS
- [x] kit/docs/changes.md says what an app's author gets

## Log

- 2026-12-23T17:34Z started: Reading how commands and mouse presses travel today. Buttons first (on the press, never while a drag is held). The sideways swipe only as a design, with its thresholds.
- 2026-12-23T17:41Z The buttons are written, on kit/t548-back-forward (d667c44d1, from the joint tree be7b21414). Not checked in a window yet: a hosted run is going (51397358143).
  - Back and Forward are now standard commands (Mod+[ and Mod+]). An app that handles them gets the mouse's two buttons with them.
  - The command runs as the button goes down, and not while another press is held. The renderer already had both rules, so its own code is unchanged.
  - With a menu or a popover open the buttons do nothing. In a dialog they run the dialog's own Back, never the window's.
  - Files keeps working with the commands it declares itself, by their ids.
  - On macOS the renderer turns the system's own three-finger swipe between pages into these buttons, so it will run them too, for a person who has turned it on.
  - The unit tests of the commands package pass (41), and the type check is clean.
- 2026-12-23T18:04Z First run of the check in a window (hosted, arm64): the buttons work; five lines failed on the check's own reading, not on the change.
  - Right in both ways of drawing popovers: each button goes one place as it goes down and its release does nothing; back at the first place does nothing; neither does anything while the first button holds a drag.
  - The failed lines read the app from its accessibility tree, which leaves out what is under an open popover or dialog. The app now writes its state to its log, and the check reads that.
  - The branch now has the evening's joint tree (kit/joint-k2), with the renderer's newer version. Second run started, with the two faults.
- 2026-12-23T18:04Z The sideways swipe is a design only, as asked: kit/docs/proposals/back-swipe.md on the branch.
  - It says when a sideways scroll becomes Back, with first values for the distance, and shows three looks for the page under the fingers. Three questions in it are the owner's.
- 2026-12-23T18:26Z The buttons pass on Linux: 12 of 12 lines, on hosted run 51402086290 (arm64, branch head 5a08af370, on kit/joint-k2). Six cases, each with popovers drawn in the window and in surfaces of their own.
  - Two faults put in on purpose were caught. Without the question about open popovers, Back moved the window behind one in a surface of its own. Without the buttons on dialogs, Back in a dialog did nothing.
  - The neighboring checks had no failure: commands, focus-dismiss, dialogs, quick-look, prototypes.
  - Not run: macOS. The step is in the kit workflow and needs a full run. x86_64 has not run either.
- 2026-12-23T18:26Z checked: kit/docs/changes.md says what an app's author gets
- 2026-12-23T18:32Z Second keys outside macOS, as the coordinator asked: Alt+Left and Alt+Right run Back and Forward. On kit/t548-alt-arrows (931768323), a small commit on top of the buttons, to land after them.
  - They are in STANDARD_ALTERNATES. A field that has the focus keeps them, to move by a word.
  - The unit tests pass (41) and the types are clean. A hosted run of the check in a window is going (51407744257).
  - Apps move Files to the standard commands in T967, after this.
- 2026-12-23T18:43Z The second keys pass in a window: 14 of 14 lines on Linux (hosted run 51407744257, arm64, 931768323).
  - With a button focused, Alt+Left goes back and Alt+Right forward. In a field that has the focus they go nowhere, empty or with the caret at its start.
  - With Alt+Left taken out of the table on purpose, the check failed as it should. The neighbors, commands and prototypes, had no failure.
  - The branch now has tree D's base (1b68b3563). On that joined tree only the unit tests and the types have run.
- 2026-12-23T19:34Z checked: The mouse's back and forward buttons run the app's Back and Forward commands, with a check on Linux and macOS
- 2026-12-23T19:34Z done
- 2026-12-23T20:08Z Alt+Left and Alt+Right run Back and Forward outside macOS, on main in edda5da46. A focused text keeps them. The sideways swipe is T973.

## Result

The buttons are on main in 0dba7ca6d, proven on Linux and macOS; kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS). Alt+Left and Alt+Right follow with the next tree; the sideways swipe is T973.
