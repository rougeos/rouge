---
id: T543
title: Inspect: a shell piece's surfaces describe their content
status: done
owner: shell surfaces agent
area: kit
created: 2026-12-22
updated: 2026-12-22T18:07Z
---

## Goal

Found by the menu bar's agent (T430): the inspect tree of a shell app lists its surfaces and nothing inside them, so a check cannot find a test id or read a text in a shell piece.

Smallest example: on the menu bar, looking for the clock's test id in the bar's tree finds nothing.

Until it does, the menu bar's checks read the display's pixels: ink where the mark sits, the width of the ink where the app's name is, two bars in different time zones that must differ. The words themselves, and the battery, are not checked. Every shell piece to come (notifications, overlays, the launcher) would be checked the same weak way.

Wanted: a shell app's inspect tree describes each surface's content as a window's does (roles, test ids, texts, frames), and the other inspect requests that take a window (find, wait for idle, a picture) take a surface.

## Done when

- [x] A shell piece's tree holds its content; the smallest example finds the clock
- [x] The requests that take a window take a shell surface, with a check for each
- [x] The menu bar's checks read the mark, the app's name, the clock's text and the battery as text; the pixel checks that stood in for them are removed
- [x] kit/docs/changes.md says it, for the authors of shell pieces

## Log

- 2026-12-22T16:36Z started
- 2026-12-22T16:39Z Read the code before building; sent the coordinator the plan:
  - Today: shell::inspect_tree is built from our own state (name, level, size, phase) and never asks the renderer, so a surface has no children. act, snapshot, idle and drawn go to the renderer's default window, which a shell app does not have.
  - The renderer at the pin reaches an overlay by its name for 'tree', 'input' and the 'windows' summaries, not for 'action', 'snap' or 'wait'.
  - Stage 1 (our backend only): the tree under each shellSurface; idle from the overlay's summary; press as pointer input at the node's center.
  - Stage 2 (the picture): the coordinator's call, a fork patch or the compositor's capture.
- 2026-12-22T16:40Z The agent's reading: a window's inspect requests go to the renderer's own inspect socket with no window name; a shell app's tree is built from our own state only (one node a surface, no children) and every other request names no window, so it finds none. The renderer reaches an overlay by name for its tree and for input, not for actions, pictures or waits. Stage 1, in our backend with no renderer change: the surface's content hung under its node, idle read from the renderer's summary, a press sent through the renderer's input path. The coordinator: go, the request names the surface from the start; the picture comes from the compositor cut to the surface (no patch on the renderer for it now).
- 2026-12-22T16:50Z Stage 1 and the picture written, at 0fc5edfe on kit/t543-shell-inspect ([skip ci]), as the coordinator chose:
  - tree: each shellSurface node holds the renderer's tree of its overlay (asked by the overlay's name), in the surface's points; nothing while hidden.
  - act, idle, drawn, snapshot take "surface" (its name); without one, the one shown, an error when none or several are (kit_core::inspect::surface_for, with a unit test); in an app with a window, a surface is an error.
  - idle: the overlay's idle and frame in the renderer's 'windows' answer, every 16 ms, two reads in a row idle with the same frame, the app answered and no picture loading; why two is in the comment.
  - act press: a pointer press at the node through the renderer's input; focus answers an error naming it.
  - snapshot on a surface answers an error; kitapp.surface_picture takes what the display shows there, checked against the surface's size.
  - Check: behaviour part shell-inspect (shard 3), shell_inspect.py; docs/backend.md, shell-surfaces.md, changes.md; the renderer candidate noted in patches/rune/README.md, Open.
  - One remote job started: 20261222-165049-e2f6 (build, unit, shell, shell-inspect, switch, then shell_inspect 5 times).
- 2026-12-22T17:03Z Reported to the coordinator for review; the menu bar item waits for the bar on main.
- 2026-12-22T17:03Z checked: The requests that take a window take a shell surface, with a check for each
- 2026-12-22T17:03Z checked: kit/docs/changes.md says it, for the authors of shell pieces
- 2026-12-22T17:03Z Remote job 20261222-165049-e2f6 on 0fc5edfe passed (267 s):
  - build passed (no new warning: the two in the backend are in scroll_record.rs and drags.rs, untouched); unit: typecheck, cargo test (a_request_takes_the_surface_named_or_the_one_shown ok), npm test, style conformance, all pass.
  - behaviour --only shell,shell-inspect,switch: 44 PASS, 0 FAIL. shell_inspect.py 5 more times: 13 PASS, 0 FAIL each.
  - Readings: the tree finds si-clock ("12:34", text, inside the 40-pt surface) and si-press; idle at rest answers in 0.02 s, named or not; right after the press, idle 0.5 s answers "not idle" (frame 26 to 29); idle 10 s answers 2.5 s later with the fader at opacity 1; the press sets "pressed 1"; focus, an unknown surface, a surface in a window app and snapshot on a surface each answer their error; the surface's picture is 1920x40, the bar's #c02040 at its end.
  - The first Done-when item's smallest example is the menu bar's clock: it is read once the bar is on main (the third item). Head 3514d724 (doc references only). Reported to the coordinator for review.
- 2026-12-22T17:03Z Stage 1 and the picture are written (kit/t543-shell-inspect, 3514d724): a shell surface's content in the tree, act, idle and drawn by the surface's name, the picture as what the display shows there. Remote job 165049-e2f6: build and unit tests pass, the shell parts 44 PASS, the new part's 13 checks pass 5 times more. The coordinator read the core's and the backend's diff whole: as ruled. Asked before the run: the new part ten times at 2 CPUs and ten at 4, since idle's two reads 16 ms apart are argued for a quiet machine; and no task id in an error text.
- 2026-12-22T17:05Z Coordinator's review: prove idle's two reads at 2 and 4 CPUs, and no task id in a run-time message.
  - The idle comment now says which condition closes which gap: a batch counts as outstanding until the overlay's loop has applied it (busy::batch_applied runs inside the update that marks the overlay changed), and that count is now asked before the overlay's state, so one read covers the app's batches; the second read guards only the renderer's own wakes. With KIT_SHELL_TRACE each read is said (idle, frame, outstanding, loading).
  - act's message on a surface no longer holds a task id.
  - Merged origin/main (changes.md: both entries kept). Head 6968c044. Job 20261222-170523-5d5d: the part once, then ten runs pinned to 2 CPUs and ten to 4, every line.
- 2026-12-22T17:12Z Proof job 20261222-170523-5d5d at 6968c044 passed: the part once (13 PASS), then shell_inspect.py 10 times at 2 CPUs and 10 at 4 (taskset, the session pinned too): 260 lines PASS, 0 FAIL.
  - At rest, idle answered in 0.016 to 0.025 s. Right after a press, idle 0.5 s answered not idle in all 20 (frame 27 to 33). Idle answered 2.51 to 2.54 s later, with the fader at opacity 1.
  - Sent to the coordinator; waiting for the go for the one workflow run.
- 2026-12-22T17:12Z The new part ten times at 2 CPUs and ten at 4 (remote job 170523-5d5d): 260 of 260 lines pass; at rest idle answers in 0.016 to 0.025 s, right after a press it answers not idle in all 20 rounds, and idle comes 2.51 to 2.54 s later. The comment now says what the second read guards: the renderer's own wakes between two loop turns; the app's batches are counted until applied. The task id is out of the error text. The coordinator gave the go for the one workflow run.
- 2026-12-22T17:14Z Coordinator's go: one workflow run, 51119854283 on 2b2a4f4a (6968c044 merged with main, cleanly). The pinned rounds of 170523-5d5d already had the reorder (880314ed is in 6968c044).
- 2026-12-22T17:34Z Landed on main as 18a7c982, on run 51119854283 (head 2b2a4f4a, every job green; arm64 and macOS). The coordinator read the six arm64 test logs: 0 FAIL, 0 UNJUDGED; the new part's 13 lines pass in 5 s. Open: the menu bar's checks move to text once the bar (T430) is on main.
- 2026-12-22T17:41Z Cleanup after landing: the local copy of the renderer at the pin (457 MB) is removed. On the remote slots no entry of this task's own remains; the suite's shared outputs are left for the next run to rewrite. Items 1 and 3 start on kit/t543-bar-text, from main at 3f948386 (the menu bar, T430).
- 2026-12-22T17:43Z Items 1 and 3 on kit/t543-bar-text (e09dcb47, main merged, [skip ci]): the menu bar's check reads the app's name, the clock and the battery as words from the inspect tree.
  - The name: Tasks, then org.example.Other, then none, following the fake feed.
  - The clock: both bars' words for the same minute, in a zone 5:30 east of UTC and in UTC.
  - The battery: Battery 57% from a fake power-supply folder; none with only the mains and a mouse's own battery.
  - Kept as pixels: the one check that the bar is drawn (black, the mark's ink).
  - Remote job 20261222-174335-7598: build, the part once, then ten runs at 2 CPUs and ten at 4.
- 2026-12-22T17:48Z Remote job 20261222-174335-7598 at e09dcb47 passed.
  - Build passed in 38 s; behaviour --only menubar,shell: 22 PASS, 0 FAIL in 26 s.
  - The part ten times at 2 CPUs and ten at 4: 140 PASS, 0 FAIL (7 checks each run). The whole job took 167 s; the per-run times were not printed (the container has no bc).
  - Words seen: name Tasks, then org.example.Other, then none; Battery 57%; no battery node with only the mains and a mouse's battery; clocks Tue Dec 22 11:16 PM and 5:46 PM (UTC), each as the check computed it.
  - The tree keeps the clock's two spaces before the time; the check compares word by word all the same.
- 2026-12-22T17:49Z Workflow run 51127922717 started by hand on kit/t543-bar-text at e09dcb47 (the pushes were [skip ci]), on the coordinator's word.
- 2026-12-22T18:06Z Workflow run 51127922717 on e09dcb47 (started by hand) passed; x86_64 did not run (nothing architecture-specific changed), nor macOS.
  - The bar's part on arm64 (behaviour-1, 4 s): menubar.shown, reserves-its-height, never-takes-the-keyboard, name-follows-the-feed (Tasks, org.example.Other, none), battery (Battery 57%), clock-follows-the-zone (11:33 PM and 6:03 PM UTC, as computed), no-battery (none): 7 PASS, 0 FAIL, 0 UNJUDGED.
  - Counts per test job on arm64 (PASS lines, and no FAIL or UNJUDGED line in any): unit-pictures 717, conformance 252, behaviour-1 361, behaviour-2 377, behaviour-3 593, behaviour-4 457.
  - The shards' check: 1789 PASS, 0 FAIL, 3 KNOWN, 0 FIXED, 0 UNJUDGED.
- 2026-12-22T18:07Z checked: A shell piece's tree holds its content; the smallest example finds the clock
- 2026-12-22T18:07Z checked: The menu bar's checks read the mark, the app's name, the clock's text and the battery as text; the pixel checks that stood in for them are removed
- 2026-12-22T18:07Z done
- 2026-12-22T18:07Z After landing: the scratch of this stage is removed; no entry of the task's own is left on the remote slots.

## Result

A shell piece can be inspected like a window, and the menu bar's checks read what it says instead of counting pixels.

The checks read from the running bar: the system menu's label, the focused app's name as it follows the compositor's feed, the battery as text and its absence when there is none, and the clock in two time zones. One pixel reading is kept on purpose, the one that proves the bar is drawn at all.

Landed as 18a7c982 and 4bddaa84. The coordinator read run 51127922717: the bar's seven lines pass, 361 lines pass in their shard, and nothing fails or is unjudged in any job.
