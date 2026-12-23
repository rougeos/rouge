---
id: T451
title: Compositor: a dragged window resists a little where it lines up with another window or the screen's edge
status: in-progress
owner: window snapping agent
area: kit
created: 2026-12-22
updated: 2026-12-23T09:59Z
blocked: The owner's trial on the laptop: the feel of the resistance, with the values hold 32, pass speed 250, gap 1 to change while trying.
---

## Goal

The owner, 2026-12-21, using the desktop on the laptop:

"New compositor task: Let's have a little bit of magnetic snapping for windows against other windows, borders. Like what macOS. Magnetic is the wrong word, more like a little resistance when it's aligned with something. Do some research first."

So: while a window is dragged, when one of its edges comes into line with another window's edge or with an edge of the screen's usable area, it holds there for a little of the pointer's travel, then lets go. It does not jump toward the edge from a distance.

Research first: what macOS does (which edges, how much travel is held, whether speed matters, how it is let go, resizing as well as moving), and what other systems do, from public documentation and behavior observed from outside.

Then a proposal with values for the owner, then the build.

## Choice

A dragged window's resistance where it lines up: the study is done, and macOS was measured. Four choices before it is built.

What macOS does, measured: it holds the window for 33 to 34 pt of pointer travel when an edge meets another window's edge or the screen's side. It never pulls a window toward an edge. Holding Option, or dragging fast, passes freely.

(1) How much resistance?
(a) 32 pt, about macOS's; my pick.
(b) 16 pt, lighter.
(c) 48 pt, firmer.

(2) After it lets go?
(a) The window moves on from where it held and the pointer stays ahead of it, as macOS does; my pick.
(b) The window jumps back under the pointer at once.

(3) What does it line up with?
(a) Edges that face each other, same-side edges of windows that already touch, the menu bar and dock's area, and the screen's edges, as macOS; my pick.
(b) Also same-side edges of windows that are far apart.
(c) The screen's edges only.

(4) When resizing by an edge too?
(a) Yes, as a second step; my pick.
(b) Moving only.

All three numbers (the hold, the speed that passes, the gap left between windows) can be changed on a running session, so you can tune them on the laptop afterwards.

You can answer with four letters, for example: a a a a.

1. a a a a: as macOS does, as measured
2. My own four letters, in a note

Lean: 1

## Answer

- 2026-12-23T04:35Z option 1: a a a a: as macOS does, as measured; For 4: Not as a second step, right for the get go.

## Done when

- [x] A written study: what macOS does, measured or cited, and what two or three other systems do; what we take and what we leave.
- [x] A proposal the owner has answered: which edges align (other windows, the usable area, the screen), how much travel is held, what speed or key lets a window pass freely, whether resizing does it too.
- [x] Built in the compositor's move (and resize, if chosen), as a pure function with unit tests seen to fail first, and a check under the headless compositor with a real drag.
- [ ] The owner has tried it on the laptop; their words recorded here. Checked by the coordinator and on main.

## Log

- 2026-12-22T07:51Z started
- 2026-12-22T07:53Z Research, first pass (public sources only, general searches).
  - macOS has done it since 10.12 Sierra (2016): against other windows' edges on both axes, the menu bar, the top of the Dock and the screen's sides; Option held passes; a fast drag passes; resizing an edge stops at an adjacent window's edge too.
  - Sources: Apple's Mac Help (Move and arrange app windows), TidBITS 2016, OSXDaily 2016, MacMost 2022, TidBITS Talk 2026.
  - No source gives the numbers (travel held, the speed that passes): only forum hearsay. Asked the coordinator whether to measure on the macOS test VM.
- 2026-12-22T07:54Z From the agent's reading (its message, 2026-12-22T07:54Z): macOS has done this since 10.12. Edges of other windows on both axes, the menu bar, the Dock's top and the screen's sides; holding Option passes freely; a fast drag passes; resizing an edge stops at a neighbor's edge too.
  - No source gives the numbers (the travel held, the speed that passes), nor whether edges in line count as well as edges that meet.
  - The coordinator allowed a measurement from outside on the macOS test machine: the agent's own two windows, synthetic pointer steps, the window's place read through the public window list.
- 2026-12-22T08:04Z Measured on the macOS test VM (macOS 27.0.1, 1472 by 920 points at scale 1), with the coordinator's yes: two windows of a small probe of my own, synthetic pointer steps of 1 point, the frame read through the public window list after each step. Folder and session removed after.
  - Meeting (my right edge to your left edge, and the other three) holds the window 1 point short of touching for about 33 points of pointer travel at 25 to 100 points a second, then lets go; the window does not catch up: the pointer keeps the 33 points it gained on the title bar.
  - Only when the windows overlap on the other axis. Sharing (left to left) holds only when the windows already touch on the other axis (a gap of 0 or 1 point), not at 2 or 5 points apart, nor overlapping.
  - A window wholly or partly behind another was not held against. The screen's left side holds the same way (at 0, no gap); the menu bar is a hard stop; the Dock holds only where it is drawn, as a window.
  - Fast passes: at 333 points a second and above, little or no hold; from 125 to 250 the runs were split (the VM's timing jitter).
  - Option held: no hold. Released while held: the window stays where it was held. Resizing an edge: the same 1-point gap and about 34 points of hold, and then the edge jumps back under the pointer.
  - One slip, fixed: the Option test left the window server thinking Option was held for three runs (seen as tiles on release); an Option key-up event cleared it, and a plain drag behaved as before.
- 2026-12-22T08:05Z Two more runs on the VM: sharing holds for left to left and for right to right alike (windows touching on the other axis). Folder and session removed again.
- 2026-12-22T08:09Z checked: A written study: what macOS does, measured or cited, and what two or three other systems do; what we take and what we leave.
- 2026-12-22T08:09Z The study and the proposal are written: desktop/compositor/docs/proposals/window-alignment.md on branch kit/t451-window-align, commit 4484849b (signed, docs only, [skip ci]).
  - The rule: a hold of 32 points, no pull, no catch-up after; meeting edges where the windows overlap, same-side edges only when they touch, the usable area's and the output's edges; covered windows do not count; above 250 points a second or with Option, it passes.
  - Three settings for the control socket (hold, pass_speed, gap) and four questions for the owner. Summary sent to the coordinator. Stage 2 waits for the owner's answer and for T448.
- 2026-12-22T08:09Z The study and the proposal are written (the agent's message, 2026-12-22T08:09Z; desktop/compositor/docs/proposals/window-alignment.md on branch kit/t451-window-align).
  - Measured on the macOS test machine, about 60 runs of synthetic 1 pt steps with the window's place read through the public window list: macOS holds a dragged window for 33 to 34 pt of pointer travel, 1 pt short of touching another window and at 0 at the screen's side. After letting go the window does not catch up: the pointer stays ahead by what was held.
  - Edges that face each other count only where the windows overlap on the other axis. Edges on the same side count only when the two windows already touch. A window whose edge is covered by another above it does not count.
  - Holding Option passes freely; so does a fast drag, somewhere between 150 and 300 pt a second (the test machine's timing did not allow closer).
  - Resizing an edge holds the same way, and there the edge returns under the pointer at once.
  - Not verified: reversing during a hold, corners, two displays, scale 2, a real trackpad.
  - The test machine's folder of this work is removed.
- 2026-12-22T08:09Z asked: A dragged window's resistance where it lines up: the study is done, and macOS was measured. Four choices before it is built. What macOS does, measured: it holds the window for 33 to 34 pt of pointer travel when an edge meets another window's edge or the screen's side. It never pulls a window toward an edge. Holding Option, or dragging fast, passes freely. (1) How much resistance? (a) 32 pt, about macOS's; my pick. (b) 16 pt, lighter. (c) 48 pt, firmer. (2) After it lets go? (a) The window moves on from where it held and the pointer stays ahead of it, as macOS does; my pick. (b) The window jumps back under the pointer at once. (3) What does it line up with? (a) Edges that face each other, same-side edges of windows that already touch, the menu bar and dock's area, and the screen's edges, as macOS; my pick. (b) Also same-side edges of windows that are far apart. (c) The screen's edges only. (4) When resizing by an edge too? (a) Yes, as a second step; my pick. (b) Moving only. All three numbers (the hold, the speed that passes, the gap left between windows) can be changed on a running session, so you can tune them on the laptop afterwards. You can answer with four letters, for example: a a a a. (1: a a a a: as macOS does, as measured; 2: My own four letters, in a note)
- 2026-12-23T04:35Z answered: option 1 (a a a a: as macOS does, as measured); For 4: Not as a second step, right for the get go.
- 2026-12-23T04:36Z started
- 2026-12-23T04:36Z The owner answered, 2026-12-23T04:35Z: option 1, "a a a a: as macOS does, as measured", with the note "For 4: Not as a second step, right for the get go."
  - So: a hold of about 32 pt; the window moves on from where it held and the pointer stays ahead; facing edges, same-side edges of windows that touch, the usable area and the screen's edges; and resizing by an edge in the same landing as moving.
  - Stage 2 given to the study's agent, on kit/t451-window-align: the rule for move and for resize, three settings changeable on a running session, checks in the headless check with their measured time. The cases the study left open (reversing during a hold, two outputs, scale 2, tiled windows) are designed in the proposal first and read by the coordinator.
- 2026-12-23T04:38Z Stage 2 started, on the owner's answer (a a a a, resizing in the same landing). Branch merged with main.
  - The key in Option's place is Alt; the compositor's own bindings are Ctrl+Logo and Ctrl+Alt+F1..F12, so it collides with none. Told the coordinator.
  - My choices for the cases the study left open sent to the coordinator; building the main path meanwhile.
- 2026-12-23T04:52Z Stage 2: the rule is built and its 23 unit tests pass on the build machine.
  - src/align.rs: one pure function for a move (aligned) and one for a resized edge (aligned_edges), with the small state of each axis.
  - The move and resize grabs call them; the scene is every other mapped window's frame (a maximized or fullscreen one only covers) and the output with its usable area.
  - The control socket has alignment and set_alignment (hold, pass_speed, gap; default true for the defaults).
  - The headless check's new step window_align is written; its first run on the build machine is started.
- 2026-12-23T04:54Z Waiting on the build machine: my run is second in line for a slot (other agents' runs hold both).
  - The run: clippy, the unit tests, and the new window_align step pinned at 2 and at 4 CPUs.
  - Meanwhile the README (the rule, its limits, the settings) and the proposal (the owner's answers, the settled cases as coordinator-reviewed) are written.
- 2026-12-23T04:56Z The gap's default is 1 point between two windows that meet, 0 at the screen's and the usable area's edges, as macOS was measured (the coordinator's reading of the owner's answer).
  - Unit test, check lines, README and the proposal follow; head d0ed3a355.
  - Its run on the build machine is queued.
- 2026-12-23T05:00Z First run of window_align on the build machine (2 CPUs, head d0ed3a355): every line passed but one, the corner resize's expected end, which counted 70 steps instead of the first motion and 70 (the window was right, 461,349).
  - Clippy clean; 157 unit tests pass.
  - The step took 24 s.
  - Fixed in d52e573c8; three rounds at 2 and at 4 CPUs and the whole headless check are running.
- 2026-12-23T05:15Z The coordinator started the desktop workflow on d52e573c8 (run 51254381001) because the build machine's queue is five deep. My remote job stays queued.
  - No push to the branch until the coordinator has read that run.
- 2026-12-23T05:25Z Desktop run 51254381001 on d52e573c failed: six existing lines on both painters (window buttons, a window moved by the person over a zone, a window on a changed output, a window whose app does not answer), none in the new step. The coordinator's reading, to be confirmed by the agent line by line: older checks' drags now meet the resistance; and one line (a window 200 points from where it should be) may be a real fault, a move made by the compositor itself meeting the resistance. Not landed.
- 2026-12-23T05:26Z Hosted run 51254381001 (d52e573c8): six checks failed, in scale_review, session_ready and server_frames on both renderers.
  - Cause: their one-motion drags (test_drag) read as slow and were held 32 points; nothing the compositor moves itself passes through the rule.
  - Fix in 08090e968: the press is the speed's first sample, so a jump at once after the press passes; no check changed.
  - The whole check runs next on the build machine.
- 2026-12-23T05:26Z The six failures are one cause, confirmed by the agent from the code and the logs: none is a move the compositor makes itself (only the two pointer grabs call the rule). The older checks drag with a press and one motion at the same instant; with no earlier sample the speed read as slow, so the window used its 32-point hold and ended 32 short, and later presses missed.
  - The 200 points in one line are that step's own subject, not a hold.
  - Fix accepted by the coordinator over turning the hold off in each check: the press is the speed's first sample, so a throw at once after the press passes and a press, a pause, then a slow approach is held. Conditions given: the zero interval, a small first motion not reading as fast, lines through real input for both sides.
  - The agent's earlier 2-CPU job had run only the new step; the whole check runs before the next hosted run.
- 2026-12-23T05:28Z The coordinator accepted the press as the speed's first sample, with conditions; met in 6e0539570.
  - The speed's interval is at least 20 ms, so a careful start (2 points in 4 ms) reads as 100 points a second and holds.
  - Three new window_align lines through real input: a jump at once after the press passes, a press then a pause then a slow approach holds, a careful start 8 points from a line holds.
  - Proposal item 9 rewritten.
  - On the old head d52e573c8, window_align passed 3 rounds at 2 CPUs and 3 at 4, 24 to 25 s each.
- 2026-12-23T05:28Z The agent met the coordinator's conditions at 6e053957 (not yet run anywhere): the speed is read over the last 50 ms of the pointer's travel and never over less than 20 ms, so a careful start next to a line is held and a throw at once after the press passes. Three new lines through real input cover both sides. The coordinator read the speed's code: a fast mouse (many events in the 50 ms) is measured over the window, not event by event, so the 20 ms floor only matters in a drag's first instants.
- 2026-12-23T05:45Z The whole check on the old head ran but printed nothing: my job script stopped at the check's failing exit before reading its log (set -e). My mistake.
  - Restarted on 6e0539570 with that fixed (run 20261223-054456-1b63): clippy, unit tests, window_align 2 rounds at 2 and at 4 CPUs, then the whole check.
- 2026-12-23T06:17Z The whole headless check passes on 6e0539570 on the build machine (run 20261223-054456-1b63), both renderers, 0 failed.
  - Clippy clean; 159 unit tests pass.
  - window_align passed 2 rounds pinned at 2 CPUs and 2 at 4 CPUs, 25 to 26 s.
  - Told the coordinator the branch is ready for the hosted desktop run.
- 2026-12-23T06:17Z checked: A proposal the owner has answered: which edges align (other windows, the usable area, the screen), how much travel is held, what speed or key lets a window pass freely, whether resizing does it too.
- 2026-12-23T06:37Z Hosted desktop run 51265318314 on 6e0539570: green, read by the coordinator; window_align took 22.3 s.
  - origin/main merged into the branch (bf8fe8528), no conflict; the joint state.rs and the check's step list read by eye.
  - The step's measured time is in the check's table (d6d2871d4, the head).
  - The joint tree has not been run yet; the coordinator starts the desktop run on it.
- 2026-12-23T06:55Z Stage 2 is on main at d7a3c538, after run 51267649567 (2,769 passes, 0 failed, 0 unjudged). Its values are for the owner to try on the laptop.
- 2026-12-23T08:35Z No agent work is open on this task: stage 2 is on main, and nothing of mine is running or unpushed.
  - What is left is the owner's trial on the laptop: hold 32, then 16 and 48; pass_speed 250, then 400 and 0; gap 1, then 0 (set_alignment on the control socket).
  - The "Built" item is left to the coordinator: the unit tests were written with the code, not each seen to fail first.
- 2026-12-23T08:35Z blocked: The owner's trial on the laptop: the feel of the resistance, with the values hold 32, pass speed 250, gap 1 to change while trying.
- 2026-12-23T08:37Z The coordinator asks for proof that the unit tests can fail: break the rule in one place at a time and list which test sees it; a break no test sees gets a test.
  - Reading the tests for this, I expect some breaks to go unseen (a resize passed by speed or Alt, the gap on a left or top edge, a still pointer during a hold), so tests for them are being written first.
- 2026-12-23T08:38Z 33 breaks of the rule, one place each, are queued on the build machine against 3af6e64f5 (run 20261223-083829-c115).
  - Seven unit tests added first, for breaks I expected nothing to see; the run says for each break whether an older test sees it or only a new one.
  - The check's careful-start line began 8 points from the line, where the speed is slow with or without the 20 ms floor, so it could not fail for the reason it names. Its first motion now lands on the line; the run proves both, with the floor taken out.
  - No line of the rule itself is changed.
- 2026-12-23T08:41Z The coordinator settled one case: a window that a fast drag leaves exactly on a line goes on freely (it is where the person put it); a pointer that arrives slowly, stops there and goes on is held.
  - The rule already did this; it is now said beside it and pinned by a unit test (c540f4770).
  - The break run is queued again on that head (20261223-084142-4796), at the end of the build machine's line.
- 2026-12-23T08:58Z The unit tests are shown to fail (run 20261223-084142-4796, head c540f4770): the rule broken in 33 places, one at a time.
  - Every break is seen by at least one test, and each of the 34 tests failed for at least one break.
  - 7 of the 33 were seen by no test on main (among them: a resize ignoring speed and Alt, a resize without the gap, a still pointer letting go); each has a test now.
  - The check's old careful-start line passes with the 20 ms floor taken out, the new one fails, as it should.
  - Clippy clean, 167 unit tests pass, window_align passes. The rest of the headless check was not run on this head: the rule's code is main's.
  - Waiting for the coordinator's hosted run and landing.
- 2026-12-23T08:58Z Every test of the alignment rule is now seen to catch something, 2026-12-23.
  - The rule was broken on purpose in 33 places, one at a time: all 33 are caught. Seven of them no test on main would have caught; each has a test now.
  - The rule itself is unchanged. The desktop's full check of this branch has started (run 51292273551).
- 2026-12-23T08:59Z The commands for the owner's trial are in the compositor's README, under "A dragged window resists where it lines up" (665108625, README only).
  - They are being run as written against a headless compositor on the build machine (20261223-085853-ec32, queued).
  - The coordinator's hosted run on the tests is 51292273551.
- 2026-12-23T09:08Z The run of the README's trial commands moved into T683's remote job (20261223-090754-f5d1), so that one job waits in the line and not two. The earlier one (20261223-085853-ec32) was stopped before it started; the commands are still not run as written.
- 2026-12-23T09:11Z The tests of every rule of the hold are on main (1ed94c20), 2026-12-23. Run 51292273551 read: all four parts pass, no failure.
  - Left: the owner tunes the values on the laptop. The commands for it are being tried as written before they go in the README.
- 2026-12-23T09:11Z checked: Built in the compositor's move (and resize, if chosen), as a pure function with unit tests seen to fail first, and a check under the headless compositor with a real drag.
- 2026-12-23T09:11Z The last tests and wordings (c540f4770) are on main as 1ed94c20, by the coordinator.
  - The README's trial commands are ready as a small commit of their own on the new main, not pushed: they go to the coordinator once remote job 20261223-090754-f5d1 has run them as written.
- 2026-12-23T09:59Z The README's trial commands were run as written on the build machine (job 20261223-090754-f5d1), with bash and with sh: every one was accepted and the values read back as the README says, the defaults at the end.
  - They are e5dd6efb3 on kit/t451-readme-trial, from main, the README only. Left: the owner's trial on the laptop.
