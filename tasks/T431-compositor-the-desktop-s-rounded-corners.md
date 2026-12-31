---
id: T431
title: Compositor: the desktop's rounded corners under the bar, and the focused window for the shell's pieces
status: done
owner: t431-corners-on
area: kit
created: 2026-12-22
updated: 2026-12-28T14:14Z
---

## Goal

The desktop in a rounded area under the menu bar, drawn by the compositor, and what a bar needs to know from it.

The owner, 2026-12-21: "I'd love to have an early version of the menu bar + the rounded corners on the wallpaper."

The look the owner tried in the canvas (T133, the black bar): the wallpaper and the windows sit in an area of their own under the bar, its corners rounded with continuous curvature, black outside them.

In the real compositor that is not the wallpaper's to draw: a window dragged into a corner must be cut by the same curve. So the compositor draws the corners above the wallpaper and the windows.
- Off by default; turned on and tuned on a running session (the radius, which corners), so that the owner can settle the values on the laptop.
- A window that takes the whole screen is not cut.
- The area starts under the space a piece reserves at the top edge.

And one thing a bar needs: which window has the focus (its app and its title), given to the shell's own pieces only, never to an app.

## Done when

- [x] With the setting on, the desktop's corners are round at any scale on both renderers, above the wallpaper and the windows and under the shell's overlays; a full-screen window is whole; off is today's picture exactly. Unit checks and the headless check, and the frame's cost measured.
- [x] A piece of the shell learns the focused window's app and title as it changes; a process that is not a piece of the shell cannot.
- [x] The owner has seen the rounded corners and settled the default (2026-12-28, told by the lead coordinator): on by default, 18 points continuous, as the windows'.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:36Z The agent's reading, approved by the coordinator before building.
  - The corners: the area is the output less the space reserved at the top edge. Drawn as small black pieces whose alpha is one minus the same continuous-curve coverage as a window's corner, above the windows and the pieces inside the area (a strip, a dock), under the bar, the overlays and the pointer. No corners under a full-screen window. Input unchanged. Never a whole-output frame.
  - The setting, on the control socket only for now: the radius in points (0 is off, and off is today's picture exactly) and all four corners or the top two. Its home later is the desktop's settings.
  - Known limit, accepted for now: a menu of a window that opens under a corner is cut like its window.
  - The focused window for the shell's pieces: a descriptor handed only to the processes the compositor itself starts as pieces, lines of JSON (a version line, then the focused window's app id and title at each change). No socket on disk; an app gets nothing. The limit written down: another process of the same person that can inspect a piece could read through it, as with the piece's own display connection.
- 2026-12-22T04:40Z started
- 2026-12-22T04:53Z Step 1 pushed: kit/t431-desktop-corners, cd06a4cc (the checks alone) and 00183563 (the corners); desktop run 50976000370.
  - The checks were seen failing on the base: no desktop_corners on the control socket, nothing drawn.
  - On the build machine, the new step passes on both renderers at 1, 1.75 and 2 and the shrink way. The corners are within 1 of 255 of the curve (exact ways), and off is the picture before, byte for byte.
  - Frame drawn in full at 1: pixman 0.62 ms on against 0.29-0.36 ms off; gles 1.18-1.36 on against 0.99-1.21 off.
  - Unit checks: the Rust coverage agrees with the shader's formula to under half a level; clippy is clean.
  - Found on the way, not mine: in the shrink way on pixman, the right and bottom edges land up to a pixel and a half from where gles puts them; noted in the README.
- 2026-12-22T05:02Z checked: With the setting on, the desktop's corners are round at any scale on both renderers, above the wallpaper and the windows and under the shell's overlays; a full-screen window is whole; off is today's picture exactly. Unit checks and the headless check, and the frame's cost measured.
- 2026-12-22T05:02Z Step 1 is green on desktop run 50976000370 (head 00183563): all four parts pass, 132 corner checks.
  - On the runner, the frame drawn in full at 1: pixman 0.46 ms with the corners against 0.45 off; gles 2.99 against 2.66.
  - The corners are within 1 of 255 of the curve at 1, 1.75 and 2 on both renderers; in the shrink way the largest difference is 48 and 49.
  - Turning them on or off draws the output once in full (every element below moves in the scene's order). After that a frame is not whole: two pointer moves damage 912 pixels.
  - Step 2 pushed: dfd4752d (the checks alone, seen failing on the base) and df182928 (the feed). On the build machine, focus_feed passes on both renderers, and shell, pieces and pieces_review are unchanged.
- 2026-12-22T05:08Z The corners are on the laptop, in a trial compositor built from this branch's first step (00183563; desktop run 50976000370 green, read by the coordinator, with its pictures), turned on at 16 points, all four corners.
  - On the laptop's GPU at scale 1.75, from the Mac hardware's coordinator: all four corners smooth, no stair steps and no seam at the squares' edges; off by default after a restart; frame times with four windows 2.5 to 3.0 ms with the corners on, 2.5 to 3.3 ms before.
  - The setting is on the control socket only, so a restart of the compositor loses it.
  - The owner is told it is ready to look at and tune: the radius from 0 to 64 points, all four corners or the top two.
- 2026-12-22T05:08Z checked: With the setting on, the desktop's corners are round at any scale on both renderers, above the wallpaper and the windows and under the shell's overlays; a full-screen window is whole; off is today's picture exactly. Unit checks and the headless check, and the frame's cost measured.
- 2026-12-22T05:11Z The feed went to both outside readers before any merge. The first gave the correctness reading (ten points: a state sent twice, latest-only not strict, cleanup at stop, a panic that could be avoided) and said it did not assess the security side; that is not worked around. The second gave the security reading.
  - Its main finding, also the coordinator's own question: a piece's child inherits the feed and the variable that names it. Ruled: only a piece that asks for the feed gets it; the launcher makes the descriptor close-on-exec and removes the variable before any app code runs; a check walks the open descriptors of an app opened by a piece, for the feed and for the piece's display connection too.
  - Any client could make the compositor build a line by changing its title, focused or not. Ruled: only the focused window's changes count, at most one line per turn of the loop.
  - The focus could be stale or wrong (a popup of another window, an unmapped window, a dead surface). Ruled: the focus is the window that owns the surface with the keyboard, and it ends when the window is unmapped.
  - Titles carry control and direction characters. Ruled: removed by the compositor before the cut.
  - Each fix has its check written first and seen to fail. Nothing of the feed merges before the security list is closed.
- 2026-12-22T05:21Z Proven on Linux by the menu bar's agent, with a probe piece handed both descriptors the way the compositor hands them: an app started by a piece does not hold the piece's display connection or its feed, early (before the piece has connected) or late. The runtime marks every inherited descriptor above the standard three close-on-exec before the first line of the piece's code. So the development strip in the image has no such hole today, and the outside reader's main finding was wrong on that point for our runtime.
  - What is real: both variables that name the descriptors reach a child started with the default environment. A child that is a Wayland client would then take its own descriptor of that number for its display connection and fail or talk to the wrong thing. The strip's opener passes a short environment of its own and is not affected.
  - The fix stays as ruled, not relying on the runtime: the launcher marks both descriptors close-on-exec itself, removes both variables before the worker starts, and hands the feed's number through the framework. The probe becomes a behaviour check.
  - The scroll fix landed meanwhile (main 8af969d2), and the image's next pin is that commit.
- 2026-12-22T05:25Z Step 2 (the feed), after both outside readings: pushed 7700d226 (the checks) and df9d2d61 (the fix); desktop run 50980687977.
  - The previous head df182928 was green on run 50977325298.
  - Changes:
  - the feed only for a piece that asks (feed = yes), never for a --shell command;
  - one line a turn of the loop, and only for the focused window;
  - control and bidirectional characters taken out;
  - the piece's queue never resends what it last gave;
  - MSG_NOSIGNAL;
  - one writable watch, kept while the socket is full;
  - popup and subsurface focus resolved to their window; unmap and surface death clear the focus;
  - stop_all closes the feeds; the pidfd leak on the fault path fixed.
  - Seen failing: 5 unit checks with the old behaviour put back; the headless check on df182928 (6 failures).
  - Locally green on both renderers: focus_feed, shell, pieces, pieces_review; 61 unit checks.
  - The kit side (close-on-exec, the variables) is t430-menubar's on kit/t431-feed-kit.
- 2026-12-22T05:35Z Step 2 after both readings: desktop run 50980687977 on df9d2d61 is green, all four parts.
  - focus_feed: 22 checks a renderer pass, none fail; the step takes 2.2 s.
  - MEASURE: 10,000 titles of the focused window built 157 lines.
  - MEASURE: 20,000 titles of 500 characters with a piece that does not read: 317 lines built, 168 read; the control socket answered in 0 ms.
  - The head and the table of findings went to the coordinator.
- 2026-12-22T05:37Z Step 2 after both readings: the compositor's side is at df9d2d61 (desktop run 50980687977, green in all four parts, read by the coordinator), the framework's side on its own branch (kit/t431-feed-kit), its workflow run in progress.
  - The coordinator read both diffs: the feed's module whole, its hooks, the launcher, the native call and the two checks.
  - Every finding of the two readers has a fix; most have a check seen failing on the old code first. Those with no check are said so in the agent's table (the cleanup at exit, the lock, the dead surface).
  - Measured: 10,000 title changes of the focused window build 157 lines, of a window without the focus none; 20,000 titles of 500 characters with a piece that does not read leave the control socket answering in 0 ms.
  - The code changed enough (how the focus is resolved, sending from the loop's idle) that it goes to both outside readers once more before it merges; started 05:40 UTC, from empty folders, the sources in the prompt.
- 2026-12-22T05:44Z Both outside readers gave a second pass on the fixed code (this time both gave a security reading).
  - They agree on one real fault: the keyboard on a surface that cannot be resolved to a mapped window kept the previous window as the focus, which is right only for the shell's own layers. A window not mapped, an orphaned popup or, later, the lock's surface would leave the bar naming, and being sent the titles of, a window without the keyboard. Ruled: the old focus is kept only for a surface positively found to be a layer surface.
  - Ruled as well: a state at most every 16 ms, a single change still sent at once; a hang-up on a piece's end noticed when the loop reports it; the launcher takes the descriptors before anything else it does, takes only a sane number that is a socket, closes what it cannot protect, and handles the piece with no surfaces.
  - Declined, with the reason in the module's text: removing more characters (joiners and tag characters are parts of emoji, direction marks are ordinary in right-to-left text); the reader draws the string isolated and clipped.
  - Judged closed by both: the repeated lines, SIGPIPE, the flood from a window without the focus, the cleanup at stop.
  - The two harness folders are emptied; the readings are kept untracked under build/t431-review/.
- 2026-12-22T05:54Z Step 2, second pass of both readers: pushed 2881299a (checks) and df9d2d61..5981d9e6 (fix); desktop run 50985075951.
  - A and K: only a surface found to be a layer surface keeps the window; an unmapped window, a dead surface or an unknown one is no focus.
  - L: a line every 16 ms at most (5,000 titles a roundtrip built 3 lines locally; 5,000 on the old code).
  - M and N: a hang-up on the watch drops the end; our end is shut down before it is dropped.
  - B to G and O: text.
  - Seen failing: the unmapped-focus and 16 ms checks on the old feed module; two unit checks with the old behaviour put back.
  - Locally green on both renderers: focus_feed (7.8 s), shell, pieces, pieces_review; 63 unit checks.
- 2026-12-22T06:02Z Step 2, second pass: desktop run 50985075951 on 5981d9e6 is green in all four parts.
  - focus_feed: 25 checks a renderer pass and none fail; the step takes 7.8 s.
  - MEASURE: 5,000 titles, each followed by a roundtrip, built 9 lines in 172 ms (13 allowed).
  - MEASURE: 2.5 s of 2 KB titles with a piece that does not read: 158 lines built, 51 read; the control socket answered in 1 ms.
  - Head and table sent to the coordinator.
- 2026-12-22T06:04Z The compositor's side of the feed is back from the two outside readers' second pass (head 5981d9e6, desktop run 50985075951 green in four parts), read by the coordinator: the diff, and the feed's own lines in the run's log.
  - Only a layer surface that takes the keyboard keeps the window before it as the focus; anything else the keyboard lands on (a window not mapped, a dead surface) is no focus. A state is sent at most every 16 ms: 5,000 title changes built 9 lines in 172 ms, where they built 5,000 before.
  - A piece that closed its end is dropped even with nothing left to send, and our end is shut before it is dropped.
  - Not landed yet: the branch conflicts with main in two compositor files since the scroll curve landed, and the coordinator lands only a tree a run has seen. The agent merges main and sends that run.
- 2026-12-22T06:15Z Merged origin/main into the branch (README and control.rs conflicts with the scroll curve; both sides kept): merge commit fef4bd76.
  - Desktop run 50987015853 on fef4bd76 is green in all four parts:
  - corners: 132 checks pass;
  - feed: 50 checks pass;
  - none fail.
  - The state.rs trace found a real path that leaves the keyboard on no window: a window's menu open while the window unmaps or its app quits. It is now T441, after T431 lands.
- 2026-12-22T06:16Z The compositor's side is on main as 649c1e10: the rounded desktop corners and the focus feed, from head fef4bd76 on desktop run 50987015853, read by the coordinator (132 corner lines and 50 feed lines pass, none fail, on both renderers).
  - The feed's other end, the framework's launcher and the function a piece reads it with, is on its own branch with its run in progress; the second item is ticked when that lands and the bar reads it.
  - Found on the way and made its own task (T441): the keyboard is left on no window when an app goes away with a menu open.
- 2026-12-22T06:58Z The feed's launcher side is on main as af6b2bfe, from head 65fa883c on run 50989266834, read by the coordinator: the feed's own 23 lines pass on both architectures, the painter's 43 against our compositor, the shell's 15 on both.
  - A piece that declares it reads the feed gets it from one call; every other app gets nothing. A child of a piece inherits neither descriptor.
  - Left: the menu bar reading it (T430's branch), and the owner's words on the corners' radius.
- 2026-12-22T06:58Z checked: A piece of the shell learns the focused window's app and title as it changes; a process that is not a piece of the shell cannot.
- 2026-12-22T08:38Z blocked: Its code is on main. What is left is the owner's trial of the rounded corners on the laptop, which needs the laptop's image at a desktop pin that holds it; the Mac coordinator has the route. No agent is at work on it meanwhile (the compositor agent is on T450).
- 2026-12-27T21:40Z blocked: The owner's trial of the rounded corners on the laptop. The image it needed is there.
- 2026-12-28T11:30Z Owner (2026-12-28, after trying Station01): turn desktop rounded corners on by default now using the same radius already picked for windows (18 pt continuous), rather than leaving them off pending the laptop trial.
- 2026-12-28T12:13Z reworded item 3 of 'Done when'; it was: Tried by the owner on the laptop through the trial compositor; their words recorded; the defaults set from what they settle on.
- 2026-12-28T12:13Z unblocked
- 2026-12-28T12:13Z The owner's decision, 2026-12-28, after seeing the test computer, told by the lead coordinator: the desktop's rounded corners are on by default from now on, with the radius already picked for windows (18 points, continuous), and the trial on the laptop is not waited for.
  - A new agent makes that the default. Full screen keeps its own rule until T1639 is built.
- 2026-12-28T12:13Z checked: The owner has seen the rounded corners and settled the default (2026-12-28, told by the lead coordinator): on by default, 18 points continuous, as the windows'.
- 2026-12-28T12:13Z assigned: t431-corners-on
- 2026-12-28T12:13Z started
- 2026-12-28T12:18Z t431-corners-on: default on (18 pt, FRAME_RADIUS) with a new default check in the headless step; c6b7588ea pushed; whole desktop and kit runs (with x86_64) started to see which checks the new default touches.
- 2026-12-28T12:47Z Ruling: the first-run setup keeps the corners as the desktop does; only the lock's cover, the sign-in screen and a full screen window are drawn whole.
  - Left: the failures of runs 52293380799 (desktop) and 52293385541 (kit) decided step by step, two pictures of the whole desktop for the coordinator, the decision record
- 2026-12-28T12:47Z t431-corners-on, stopping at the coordinator's word: kit/t431-corners-on at 6c68c4365 (default on, new checks; not finished).
  - Left: the desktop run 52293380799 is red where older checks meet the new corners (decide per step), then reruns, faults, cost, pictures. Kit's arm64 passed (52293385541).
- 2026-12-28T12:55Z started
- 2026-12-28T12:55Z Resumed by an agent of the same name at 6c68c4365. Going through the failing steps of desktop run 52293380799 one by one.
- 2026-12-28T13:03Z The failing steps are decided; pushed 0f13906a1, with hosted jobs trying it.
  - The step `run`, the desktop as it starts, now expects black in the screen's four corners.
  - Eight steps judge what a window, a layer or the wallpaper itself has in the screen's corners, and start without the desktop's: shell, window_frames, server_frames, shapes, shape_review, app_scaled, wallpaper, fills. One shared place says why (`no_corners`). So do the two rounds of the virtual card with a maximized window.
  - Found: in run 52293380799 the parts 2 and 5 broke off in the new step (a name that was gone), so the steps after it had not run at all.
  - Kit's x86_64 jobs of run 52293385541 are all green.
  - A trial reads every picture a check takes and says which looks at a pixel under the corners, to find checks that are green and test less.
- 2026-12-28T13:25Z The hosted jobs on 0f13906a1.
  - The new lines pass, 162 on both renderers and at every scale, six times over. Five faults put back one at a time are each caught by the line meant: square by default (the old default), "default" as off, a screen added square, the corners drawn over the lock's cover and the sign-in screen, the corners gone after the lock opens.
  - The frame drawn in full at 1: pixman 0.49 ms with them, 0.48 without; gles 3.10 to 3.16 against 3.05 to 3.09. Two moves of the pointer damage 912 pixels either way.
  - Two of kit's checks were green and tested less: they read the bare desktop's color at the screen's corner, which is black now (material, several-windows). They read it beside the corner (55a95ec17).
- 2026-12-28T13:44Z Every read that the checks make under a corner was looked for, in all 276 steps and in the 19 framework parts that read the compositor's pictures.
  - 8651 lines pass on both renderers (aarch64). Two fail, both held_pictures: a hosted runner has no graphics node, so it is not judged there. It passed in the workflow's run 52293380799.
  - No further step needs a change. The framework's two repaired parts pass (178 lines).
  - Both pictures of the whole desktop, at scale 1 and 2, looked at: the corners are round and clean, with a window in one of them.
  - kit-coordinator takes 4ae8fcf0c into the 60th build; the whole runs are the joint's. A short x86_64 job (gh-52307064515) runs the changed steps there.
- 2026-12-28T13:57Z The changed steps pass on x86_64 too (gh-52307064515, 4ae8fcf0c): 1365 lines, then desktop_corners twice more, 162 each.
  - The frame drawn in full there: pixman 0.19 ms with the corners, 0.18 to 0.19 without; gles 0.92 to 0.97 against 0.93 to 0.96.
  - Left for the joint's run: the whole desktop and kit runs, held_pictures among them. The decision record is the coordinator's; its facts are in the agent's report.
- 2026-12-28T14:14Z done

## Result

On main in the 60th build (1b5a23aa6): the desktop's corners are rounded by default, 18 points with continuous curvature, as the windows' are.
A radius of 0 turns them off. The lock screen, the sign-in screen and, for now, a window that fills the screen are drawn whole; full screen is T1639.
