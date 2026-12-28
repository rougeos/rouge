---
id: T2411
title: Compositor: a window's drag stands still for 300 ms on arm64 with the graphics painter
status: done
owner: t2411-drag-stop
area: kit
created: 2026-12-28
updated: 2026-12-28T17:52Z
parent: T1591
---

## Goal

In the whole runs on arm64, the check of a window's drag with the graphics painter finds 280 to 300 ms between two pictures of one drag. It then says "not judged", so the run stays green and nobody saw it.

It was judged and passed on 658bf0896 and is there from dee5decaf on (2026-12-28). Between them are two changes: a foreign window's title bar like one of ours (T828) and the closing order (T2200). x86_64 passes in all of them.

Found by the agent of T1922. Three runs of the step by itself showed it each time, so it is no accident of one machine.

## Done when

- [x] The cause of the stop is known, with the commit that brought it, or it is shown to be the test machine's
- [x] A window dragged with the graphics painter on arm64 shows no pause that a person would see, and the check judges it again
- [x] Told whether x86_64 and a real machine have it too

## Log

- 2026-12-28T15:04Z started
- 2026-12-28T15:08Z One hosted job per processor type started (gh-52322361997 arm64, gh-52322369399 x86_64): 658bf0896, 8594a4397, dee5decaf and main's head built on one machine, the step `speed` on each twice in turns, then a drag traced by the parts of each frame.
  - Read meanwhile: the title bar has had a blur of its own since T828, and the check starts each step from a small shader cache. First guess to test: shaders that the driver compiles at their first draw.
- 2026-12-28T15:18Z Measured on arm64 (gh-52322361997, four versions built on one machine):
  - 658bf0896 has no stop: no drag's motion waits 1 ms. 8594a4397 (T828) has it, 184 ms; dee5decaf 183 and main's head 185. So T828 brings it, and T2200 adds nothing.
  - It is the third motion of the drag, once. A second drag in the same compositor has none.
  - The time is in two draw calls of the blur's filter, the first halving (77 ms) and the first doubling (110 ms), all on the processor in the drawing thread. In a compositor that starts from the shader cache the first one left, the first drag waits under 1 ms: it is the software driver compiling.
  - On this faster machine the stop is just under the check's 200 ms, and the step passes with it (66 frames instead of 75). Main's head was at 200 and 201: not judged.
  - The same two programs were compiled already as the window opened. Reading: this driver makes another version for a picture whose side is a power of two. gh-52324239358 (arm64) and gh-52324249556 (x86_64) try that, and the driver's cache switched off.
  - The product takes pixman where only a software device is there (udev.rs, SOFTWARE_DEFAULT), so no person's drag is drawn with this driver.
- 2026-12-28T15:24Z Cause known, told to kit-coordinator (gh-52324239358 arm64, gh-52324249556 x86_64):
  - The software driver makes another version of a shader when a side of the picture it reads is a power of two. The blur reads 416x256 at the window's opening and 480x320 in the drag, so it compiles twice.
  - Foretold and seen: a window 30 points higher has no stop in the drag. Its second compile comes half a second after the release. With the driver's cache switched off the stop is there every time.
  - x86_64 has the stop too: 115 to 128 ms, under the step's 200 ms, so it passed in silence.
  - Proposed: no change in the compositor, the check's warm-up drags such a window, and the step is red on a stop of its own over 100 ms. Waiting for the answer on the first; the check is being written.
- 2026-12-28T15:25Z kit-coordinator accepts: no change in the compositor; the check's warm-up drags a window with our bar; a stop of the compositor's own over 100 ms is red.
  - Not measured: that a real chip does not compile in a drag. It is what I know of the drivers, not a reading. The reading on the Intel test machine becomes a task of its own and blocks nothing.
- 2026-12-28T15:25Z checked: The cause of the stop is known, with the commit that brought it, or it is shown to be the test machine's
- 2026-12-28T15:29Z The check is written: commit 55ee792ea on kit/t2411-drag-stop.
  - The warm-up drags a window with our title bar on the software driver, and its line says how long the drag stood still.
  - The step takes away what the machine kept from the compositor: its wait for a core, no more of it than other programs ran, and what the host took. Over 100 ms left is red.
  - Six faults in the rule itself were put back in a plain Python run, and each turned its own cases red.
  - UNJUDGED lines of the compositor's parts are warnings on the run. `ci status --unjudged` prints them too, when asked.
  - Running: the step with three faults put back, on both processors, and the compositor's whole check.
- 2026-12-28T15:29Z Running: gh-52326324730 (arm64) and gh-52326336442 (x86_64), the step with three faults put back, three rounds; run 52326341524, the compositor's whole check on both processors.
  - The reading on a real chip is T2420.
- 2026-12-28T15:37Z arm64, gh-52326324730, three rounds on 55ee792ea:
  - As committed: green 3 of 3, at most 22 ms in the drag; the warm-up's own drag stood still for 254 to 260 ms.
  - Warm-up without its drag: red 3 of 3 (271 to 283 ms). A pass of 150 ms in mid-drag: red 3 of 3 (151 and 152 ms), and once of once on pixman.
  - Compositor on one core with 60 other programs: foretold UNJUDGED, seen red 3 of 3. Of 542 to 569 ms the rule finds only 362 to 437 to be the machine's. That is a fault of the rule: a loaded runner would be a false red. Next: the run and the wait of every thread, before the rule is changed.
- 2026-12-28T15:52Z x86_64, gh-52326336442: as on arm64. As committed green 3 of 3, the two faults red 3 of 3 each, the busy machine red in 2 of 3 rounds.
  - Why, from the run and the wait of each thread (gh-52327842954 arm64, gh-52327853685 x86_64): the thread that draws sleeps many times in one picture while its other threads wait for the core, one after another. Only the longest of those waits was counted.
  - Rule changed in 92267589a: all waits are added up, no more than other programs ran, and never what the thread that draws ran itself. What it cannot tell on a busy machine: a stop of our own that is a sleep; that one can be UNJUDGED.
  - The compositor's whole check on 55ee792ea (run 52326341524): 8 of 8 parts on arm64 and on x86_64, no UNJUDGED line. It had the old rule.
  - Running on 92267589a: gh-52330347843 (arm64) and gh-52330376584 (x86_64), the faults again and a machine with 2, 8 and 40 other programs a core.
- 2026-12-28T16:04Z arm64 on 92267589a, gh-52330347843: 31 of 31 runs as foretold.
  - As committed: green 4 of 4 (3 with OpenGL ES, 1 with pixman), at most 22 ms in the drag.
  - Red: the warm-up without its drag 3 of 3 (273 to 284 ms), a pass of 150 ms in mid-drag 4 of 4.
  - Busy machine, nothing wrong: 2 other programs a core green 3 of 3; 8 and 40 a core, and 60 on one core, UNJUDGED 10 of 10. None red.
  - Busy machine with a stop of our own, 8 programs a core: red 7 of 7, by computing and by sleeping.
  - Started: the compositor's whole check on 92267589a, both processors.
- 2026-12-28T16:07Z x86_64 on 92267589a, gh-52330376584: every drag as foretold, 31 of 31.
  - As committed: green 4 of 4, at most 22 ms. Warm-up without its drag red 3 of 3 (168 to 180 ms), a pass of 150 ms red 4 of 4.
  - Busy machine, nothing wrong: none red (green or UNJUDGED, 13 of 13). With a stop of our own: red 7 of 7.
  - Three of the four runs with 40 other programs a core broke off later in the step, after the drag was judged: the check's own `sleep 60` had ended when the step asked for it. That is from the load I made, most likely by a step longer than 60 s (read from the code, not timed). No other run has it.
  - Still going: run 52332427693, the compositor's whole check on 92267589a.
- 2026-12-28T16:19Z checked: A window dragged with the graphics painter on arm64 shows no pause that a person would see, and the check judges it again
- 2026-12-28T16:19Z Ready to land: kit/t2411-drag-stop at 92267589a, on 8f2aa4d65. Told to kit-coordinator for the 64th.
  - Run 52332427693, the compositor's whole check: 8 of 8 parts on arm64 and on x86_64, no line UNJUDGED.
  - Not seen yet: the warning on a real run, as nothing was UNJUDGED.
  - Open: a real graphics chip is not measured (T2420).
- 2026-12-28T16:21Z checked: Told whether x86_64 and a real machine have it too
- 2026-12-28T17:17Z done
- 2026-12-28T17:49Z The repair of the check that ends when a drag stands still had taken the exit code of the wrong command: from 17:16Z every part of the compositor's run was green whatever failed. Repaired on main (2c62e1055), found by the agent of T1922.
  - The runs of the 64th on main and of the joint 65th were read again by their lines: all 16 parts of each ended with nothing failed.
- 2026-12-28T17:52Z A mistake of this task, found by t1922-typing-build and repaired by kit-coordinator (2c62e1055): the step with the new warning took the exit code of tee, so a part of the whole check was green whatever failed, from the first push of kit/t2411-drag-stop (15:29Z) on. This task's proof was read again by its lines: run 52332427693, 16 of 16 parts reached 'PASS: 0 failed', no line FAIL. It holds. Of the other finished runs with that step one had hidden a red: 52347949285, kit/t1922-switching.

## Result

On main with the 64th build (642944739). A window's drag no longer stands still on arm64.
