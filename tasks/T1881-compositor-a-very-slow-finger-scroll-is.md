---
id: T1881
title: Compositor: a very slow finger scroll is not partly lost in wxWidgets apps
status: done
owner: t378-toolkit-look
area: kit
created: 2026-12-27
updated: 2026-12-27T18:41Z
---

## Goal

Found while T1844 was tried: in the widgets that wxWidgets draws itself, a very slow scroll with two fingers is partly lost. These widgets take whole steps only, and what is less than a step is dropped each time.

An idea to try first: where the compositor sends the finger's movement, it sends whole steps too and carries the rest over to the next movement.

Small, and after the pieces that people wait for.

## Done when

- [x] The cause is read in the code and shown with a recorded slow scroll
- [x] A slow finger moves a list in a wxWidgets app as far as a fast one does, and other apps scroll as before

## Log

- 2026-12-27T15:33Z What was measured while T1844 was built (hosted job gh-52026393218 and the ones after it, arm64):
  - Known as GTK 3, a finger's 100 points move a wxWidgets list 147 points and a plain page 52. Before T1844 it was 840 and 300 in the apps that were not recognized.
  - A very slow finger does not move them at all, and a slow one moves them a third less than it should. These apps drop, at each movement, what is less than one unit.
  - FileZilla and Poedit were always recognized and have the fault too. The sound recorder and Aegisub have it since T1844.
  - In the code: finger_step in desktop/compositor/src/scroll.rs already carries a rest, but in steps of 1/256 of a point. To try: whole steps for these apps, with the rest carried over.
  - To find out first: how the compositor can tell such an app apart, as other GTK 3 apps take the parts of a step and should scroll as before.
- 2026-12-27T15:33Z assigned: t378-toolkit-look
- 2026-12-27T15:38Z Read ahead while T2065's runs go; nothing is built. The cause is in wxWidgets' public source (src/gtk/window.cpp, scroll_event, 3.2.8 and its main branch).
  - For each movement it hands its widgets a whole number, 120 for a wheel's click, and drops what is behind the point. GTK 3 makes 12 of these units from each point that the compositor sends.
  - So a slow movement that is divided by about 5 on its way comes out as 0. It fits the numbers of hosted job gh-52028164706: with a quarter of a point a frame, a widget that reads the wheel itself did not move at all; with one point a frame it moved a quarter less than with four.
  - To try: for these apps the compositor sends steps of a quarter of a point, which are 3 whole units, and carries the rest. A twelfth of a point would be finer, but the protocol cannot carry it exactly, and wxWidgets would drop a unit again.
  - Only for apps with wxWidgets loaded, which toolkit.rs sees already. Other GTK 3 apps keep their finer steps.
  - It touches the same lines as T2091, so it starts from a main that has that.
- 2026-12-27T15:56Z started
- 2026-12-27T15:59Z Written on kit/t1881-slow-scroll (b506bca5b), on top of T2091's branch; a hosted run tries it
  - wxWidgets has a mark of its own now, and is GTK 3 in all but the steps: a quarter point, and what is left goes with the next movement.
  - The steps are of the app's own points. A window shown at three quarters divides once more, which would have broken them, so that division now goes to the nearest value the protocol carries. Other GTK apps lose a little less there too.
  - The checks count what wxWidgets would keep of each movement. The run has them without the change and with it, then real wxWidgets windows and a plain GTK 3 one.
- 2026-12-27T16:15Z Tried with real wxWidgets windows in a hosted run (arm64): a slow finger is no longer lost
  - For 100 points of a finger in steps of 4, 1, 0.5, 0.25 and 0.1: a widget that reads the wheel itself went 200, 200, 200, 0, 0 of its units, and goes 213 each time now. The editor stood still in the last two, and moves as far as before in all five.
  - A plain GTK 3 window at full size goes 100 each time, before and now.
  - At three quarters of the size that window lost up to 9 of 100 in a slow scroll. It goes 100 now too: the distance was cut on its way to the app, and is rounded now.
  - The compositor's checks: 9 fail without the change, with it all 583 pass on both renderers. The unit tests pass at seven scales of the screen.
  - Written down in the compositor's page on toolkits. The desktop workflow runs on the branch.
- 2026-12-27T16:15Z checked: The cause is read in the code and shown with a recorded slow scroll
- 2026-12-27T16:15Z checked: A slow scroll over a list in a wxWidgets app moves it by as much as the fingers moved, and other apps scroll as before
- 2026-12-27T16:16Z unchecked: A slow scroll over a list in a wxWidgets app moves it by as much as the fingers moved, and other apps scroll as before
- 2026-12-27T16:16Z Item 2 waits: so far only the list that GTK draws was measured. The one that wxWidgets draws itself is measured in a second run.
- 2026-12-27T16:34Z The list that wxWidgets draws itself is measured: it never lost a slow scroll
  - For 100 points of a finger it goes 125 to 150, by whole rows, at every speed, before and now. Its text field goes 223, the same before and now.
  - Only widgets that read the wheel themselves lost any: the editor, and what an app draws by itself.
  - So item 2 holds in this sense: a slow finger moves everything as far as a fast one. It does not in the strict one, 100 for 100, which these widgets do not do at any speed. The coordinator says which was meant.
- 2026-12-27T16:41Z The desktop workflow is green on the branch, all four parts (arm64; x86_64 not run)
  - T2091 is on main now, so main is merged into the branch. What is left against main is this change only. The workflow runs once more on that.
- 2026-12-27T16:42Z reworded item 2 of 'Done when'; it was: A slow scroll over a list in a wxWidgets app moves it by as much as the fingers moved, and other apps scroll as before
- 2026-12-27T16:42Z checked: A slow finger moves a list in a wxWidgets app as far as a fast one does, and other apps scroll as before
- 2026-12-27T16:42Z Item 2 is reworded by the coordinator, and holds as it reads now
  - One thing goes better than before, not as before: a GTK app shown at three quarters no longer loses up to 9 of 100 points in a slow scroll.
  - The page on toolkits says that wxWidgets' list and text field go further than the finger at every speed, with the figures. That commit (af871df77, only the page) is pushed when the running workflow has ended.
- 2026-12-27T17:04Z Handed in: kit/t1881-slow-scroll, af871df77
  - The desktop workflow is green in all four parts with main merged in (52139262273, arm64). The commit after it changes only the page on toolkits.
  - Not checked: the desktop workflow on x86_64, a real touchpad, the image.
  - The branch kit/t1881-trial is a trial and never lands.
- 2026-12-27T17:04Z blocked: the coordinator's landing
- 2026-12-27T18:41Z done

## Result

On main with 993d12960. A slow finger moves a wxWidgets list as far as a fast one: quarter points are sent, and the rest goes with the next movement. The whole run 52149312574 was read job by job on both processor types and macOS.
