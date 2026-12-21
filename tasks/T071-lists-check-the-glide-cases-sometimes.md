---
id: T071
title: Lists check: the glide cases sometimes find the list not gliding
status: done
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-17T12:07Z
---

## Goal

In the components behaviour suite, lists.py's glide cases (regroup, remount, rekey during a glide) fail as a group for one kind of list per run with "not gliding at the change" and scroll [0, 0]: the fling the check sends did not move the list, so the case has nothing to judge.

Seen for the virtual list on one run (machine under load, tree without the glide fix) and for the template list on the next (quiet machine, tree with the glide fix, T066), 3 cases each;

the other kinds pass in the same runs, and the same checks passed on the run before.

Find why the fling does not take (the pointer not over the list, the events' timing against the new release estimate with its 2 ms minimum gap and 0.2 s reset, a first scroll swallowed),

make the case set up what it depends on and retry or fail with the reason, and say whether the product has a fault here:

a fling that sometimes does not glide on Linux would be one, and after T066 that question is real.

## Done when

- [x] The cause, reproduced.
- [x] lists.py passes 5 runs in a row on main, alone and with a compile running beside it.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T06:15Z started
- 2026-12-17T06:17Z Reproducing on main (415cb88) in the build machine: lists.py glide cases, three runs, with the window's scroll events and offsets recorded.
- 2026-12-17T07:06Z Not reproduced on main in the build machine: lists.py alone passed 3 runs (glide cases only), 2 full runs, and 3 full runs beside a compile looping from scratch.
  - Found on the way: each event of the check's flick is 360 pt (6 events, 2160 pt in 50 ms), so the list reaches its end during the fingers in every case, with or without T066.
  - Now running the suite as the coordinator does (behaviour.sh, one session for every part, lists.py last), with diagnostics.
- 2026-12-17T07:15Z coordinator: the first run of the checks on GitHub Actions on today's main (run 49995057481) shows it on a quiet machine: behaviour on x86_64, 404 PASS and 8 FAIL, all lists.tmpl.*.glide from add-mid on (scroll [0, 0], not gliding at the change);
  - behaviour on arm64 in the same run, 412 PASS, with lists.tmpl.rekey.glide gliding to [360, 916]. So it is not load. The x86_64 behaviour log is the artifact kit-logs-behaviour-X64 of that run.
- 2026-12-17T07:37Z Cause reproduced (2 of 2 suite-shaped runs on the arm64 build machine): the test session's held virtual keyboard (wtype -s 86400000) exits after 500 s, because wtype sleeps with usleep(ms*1000) in 32 bits (measured: 502 s).
  - The seat loses its keyboard, the window is blurred (recorded focus false), and the renderer then treats the pointer as gone: on blur window_focus calls cancel_pointer, which calls pointer_leave, and the host's wheel handler drops every delta while pointer_left() holds, until the pointer moves.
  - The check moves to the same centre for all cases of a kind, so one kind stays dead until the next. A product fault in the renderer: a window that loses focus does not scroll under a still pointer.
  - Test fixes: session.sh holds the keyboard for 66 minutes; lists.py moves the pointer before every flick and names a flick that did not move the list.
- 2026-12-17T07:37Z checked: The cause, reproduced.
- 2026-12-17T07:37Z Test fixes committed (7410911, on main ecfe43e) and pushed to kit/t071 for the kit workflow on both architectures.
- 2026-12-17T07:44Z macOS, by reading the code (not tested on the owner's Mac): the same path runs there.
  - The macOS host delivers Focused(false) on Cmd-Tab away into the same RuntimeCore::window_focus, whose cancel_pointer clears the pointer's position.
  - AppKit still sends scrollWheel to an inactive window under the pointer, and winit forwards it, but the host's wheel path finds no pointer position (rt.pointer() is None) and drops every delta.
  - Focus regained by Cmd-Tab with the pointer at rest does not restore it either (hover_dirty is set but the position stays empty), and a two-finger scroll moves no pointer.
  - So after switching apps, a scroll over our window does nothing until the pointer moves: likely what the owner has felt as scrolling sometimes doing nothing.
- 2026-12-17T07:44Z Checks for the fault itself: blur.py (behaviour suite, last), with session.sh blur/focus (the seat's keyboard taken away and given back) and kitapp.blurred().
  - On the current pin: scroll over the blurred window FAIL (no frame moved the list), scroll after refocus without moving FAIL, release after blur activates nothing PASS. lists.py's pointer move before each flick is back, marked temporary until the pin has the fix.
- 2026-12-17T07:46Z Renderer fix: commit 4a46dd486 on the fork's patched head 8816a847e (renderer branch t071-blur), builds against kit (type-check only).
  - Blur keeps the pointer's resting place apart from its position (PointerState::blurred_at); the host's wheel, pinch, rotation and magnify paths use it;
  - refocus puts it back; a real move or leave clears it.
  - Presses, drags and the key-held press are still cancelled, and hover still goes. blur.py with the fix: 4 of 4 pass; on the current pin the two scroll checks fail.
  - Checks on kit branch t071-blur-checks (3a2d7b8), waiting for the pin.
- 2026-12-17T08:11Z coordinator: the session fix is on main (its own run 50003192573: all ten jobs pass on both architectures, behaviour included).
  - The renderer fix is on the fork as e9b387047; it and the blur checks land with the next pin move (branch kit/land17 and its follow-up).
- 2026-12-17T08:18Z coordinator: combined run 50003851623 (pin e9b387047 + blur checks + T016 + T017): behaviour green on arm64 and x86_64, 438 components checks each, the four blur checks pass on both;
  - pictures red only for T016 and T017's own failures. The pin move and the blur checks go through their own run on kit/land18 and land first.
- 2026-12-17T08:29Z lists.py (with the temporary pointer move) on main's tree, build machine: 5 runs in a row alone, 0 failures each;
  - 5 runs in a row beside a compile looping from scratch (118 builds), 0 failures each. kit/t071 run 50003192573 (session fix alone, no pointer move in lists.py): behaviour green on arm64 and x86_64.
- 2026-12-17T08:29Z checked: lists.py passes 5 runs in a row on main, alone and with a compile running beside it.
- 2026-12-17T09:56Z Pin e9b387047 is on main. Nudge removed from lists.py (one move over the viewport kept, as before the nudge) on kit/t071b, 673c1e0; the workflow run on it is what closes the case.
- 2026-12-17T12:06Z kit/t071b (673c1e0, nudge removed, pin e9b387047): workflow run 50025892936 passed on both architectures, behaviour included (arm64 14m42s, x86_64 14m11s): the glide cases and blur.* pass with no move before the flick.
  - Ready for the coordinator.
- 2026-12-17T12:06Z coordinator: the pin move to e9b387047 and the blur checks are on main (1f2e849).
  - Read before landing: run 50008701998 on kit/land18, all ten jobs green on both architectures (components 416, tasks 90, worker 11, conformance 186, the four blur checks).
  - Main's own run 50015895385 green.
  - On the Mac: the module rebuilt, the canvas reopened from main on Scrolling: compare with 118 entries and no errors in its log, the Tasks app and the AppKit reference window reopened.
  - Left: the temporary pointer move in lists.py comes out (kit/t071b), then done.
- 2026-12-17T12:07Z checked: The cause, reproduced.
- 2026-12-17T12:07Z done
- 2026-12-17T12:07Z checked: Checked by the coordinator and on main.

## Result

The list-glide failures had two causes, both fixed and on main since 2026-12-17.
- (1) The test session's held keyboard died after about 500 s (a day asked of the tool overflowed), so the window lost focus mid-suite: the session now holds it for the session and fails by name if its keyboard or pointer has gone (3349056).
- (2) A real renderer fault on every platform:
  - a window that lost focus forgot the pointer's place, so a scroll over an inactive window, or after refocus with the pointer at rest, did nothing until the pointer moved:
  - fixed on the fork (e9b387047, pinned in 00da743), held on drawn frames by four blur checks.

Read by the coordinator: runs 50008701998 (pin and blur checks) and 50025892936 (the glide cases without the temporary pointer move), all ten jobs green on both architectures; main's own run 50015895385 green.

On the Mac the canvas runs the fixed renderer; the macOS path is confirmed by code reading and by the owner's own try, not by a check (no synthetic input on the owner's Mac).
