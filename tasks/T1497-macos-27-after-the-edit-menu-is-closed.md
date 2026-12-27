---
id: T1497
title: macOS 27: after the Edit menu is closed with Escape, nothing has the focus, now and then
status: done
owner: t1497-menu-focus
area: kit
created: 2026-12-24
updated: 2026-12-25T05:52Z
parent: T1034
---

## Goal

On macOS 27 the check `edit-menu.mac.no-field` failed in two of about twenty runs (51525934625 and 51654897992). It never failed on the other macOS.

It is the first check after the window opens. The Edit menu in the app's own menu bar is opened with nothing focused and closed with Escape. What opened it should then have the focus, and nothing has. Every later check of the same runs passes.

Not known: whether the window was not the active one yet, which would be the test's start, or whether the focus is lost, which a person would notice as a keyboard that does nothing after Escape.

The macOS 27 job decides no run today. This is to be settled before it does.

## Done when

- [x] The check prints whether its window was the active one when the menu closed, and the cause is known from a run in which it failed
- [x] The fault is repaired, or the test begins only once its window is active; ten runs in a row on macOS 27 pass

## Log

- 2026-12-24T20:34Z Kit coordinator: also on macOS 27, to look at in the same go: scroll.mac-flick.glides-reduced-motion could not be judged in two runs in a row (51653501697 and 51657808868). The movements the test sends reach the window 0.2 and 0.8 ms apart, which holds no speed. The Edit menu's check passed in both.
- 2026-12-24T20:37Z Kit coordinator: edit-menu.mac.no-field failed in two more runs on macOS 27 (51656213963 and 51658190825), the same way: nothing has the focus after the menu is closed. That is four runs now. It passed in main's run and in the thirteenth's.
- 2026-12-24T23:22Z Red again on macOS 27, in the fourteenth build's run (51680779048): the menu's Copy with no field in focus reached nobody, where the app's own command was expected. macOS 26 passed the same check in the same run.
- 2026-12-24T23:22Z Correction to the last entry: the same failure as before, nothing has the focus after the menu is closed (got none, want the menu's own button). The fifth run.
- 2026-12-24T23:22Z assigned: t1497-menu-focus
- 2026-12-24T23:22Z started
- 2026-12-24T23:25Z Read of the code: nothing has the focus when the menu closes if the menu was closed by anything but a key (focus returns to a menu title only when the keys moved it: the title keeps a press from focusing it), for one the window losing the keyboard (activation.rs dismisses the open menu). Also found: mac_input.py asks macpointer to 'activate' the app, a command removed in 34ded537f, so the check has activated nothing since it was written. Neither is proven the cause yet.
  - A trial on macOS 15 and 27 (kit/t1497-mac-trial) is running 60 starts, quiet and busy, with the window's keyboard and the focus traced.
- 2026-12-24T23:55Z 240 starts of the check's app on macOS 27 and 240 on macOS 15 (quiet and busy) did not fail once (run 51686051519): the window has the keyboard about 80 ms after its first frame, well before the first press. So the start alone is not it.
  - Run 2 of the trial runs the check as the job does, after reader_rows_mac, many times, and the flick's check with the poster as on main and with its events kept apart.
- 2026-12-25T01:08Z Run 2 (51689824605): the job's order (reader_rows_mac, then the menu) failed 0 of 33 on macOS 27 and on 15. One difference left: the job's flick step turns Reduce Motion off for every later step, so the menu plays its exit there; the trial had not. Run 3 asks the question with it off.
  - The flick: the poster on main sends late events together (0.0 ms apart, seen), and even kept apart it wakes 40 to 90 ms late from usleep. Run 3 tries a spin and a latency-critical activity.
- 2026-12-25T01:43Z Reproduced (run 3): with Reduce Motion off, as the job's flick step leaves it, 9 of 200 starts on macOS 27 fail and 0 of 200 on 15. In every failing start the window has the keyboard, and the menu never gets the focus as it OPENS; Escape still closes it, and there is then nothing to give back. So not the test's start: the focus into the menu is lost by the framework or the renderer. Run 4 traces the renderer's modal focus.
  - The flick: the runner's sleeps wake up to 90 ms late; a poster that watches the clock was judged 12 of 12 times on each macOS. On the branch.
- 2026-12-25T02:03Z Run 4 (51703729789), 4 of 150 failed, names it: in each failing start the menu bar's menu is drawn non-modal (opened by the press, held) and is never drawn modal, so it never takes the focus; Escape closes it through the non-modal path. The release of the press does not reach the menu. Run 5 traces the button and the trigger's up.
- 2026-12-25T02:23Z Run 5 (51706290138): in the failing starts the app is sent the press and never the release: no released button reaches the renderer's window, and the title's held press ends only when Escape cancels it. The menu rightly stays held. Run 6 follows the release (the system, AppKit, the view) and tries the input hold off.
- 2026-12-25T03:08Z Cause, from failing starts (run 51710592647, 14 of 150 and, with the input hold off, 12 of 150 on macOS 27): the posted release is never taken by the system. Its own count of releases does not move and it takes the button for held; the app is sent a press and no release, so the menu stays held and never takes the focus. A fault of the check's input, not of the framework: a person's button does not do this.
  - Repair: macpointer posts a release again when the system has not taken it in 100 ms (on kit/t1497-menu-focus). Run 8 asks it 260 times, and 150 times without it.
- 2026-12-25T03:48Z Run 8 (51714591125), with the release posted again when lost: 0 of 260 starts failed on macOS 27 and on 15; the same run without the repair failed 13 of 150 on 27. It never had to post again, so the repair is smaller now: macpointer waits until the system has the release, and fails loudly if it never does. The flick's poster also watches the clock instead of sleeping (run 8 still had main's poster: 2 of 12 not judged on 27). Run 9 asks the final state.
- 2026-12-25T04:28Z Run 9 (51719645067), the final state (kit/t1497-menu-focus at 44ab7097b). Passed.
  - macOS 27.0.1: repaired 0 of 200 quiet and 0 of 60 busy, edit-menu.mac all PASS, without the repair 14 of 150 failed.
  - macOS 15.8.3: repaired 0 of 200 and 0 of 60, edit-menu.mac all PASS, without the repair 0 of 150 (never seen on 15).
  - Flick: 12 of 12 passed on each, none UNJUDGED.
  - The runner labelled macOS 26 no longer exists; the other macOS job is macos-15.
  - Ready for the coordinator.
- 2026-12-25T04:28Z checked: The check prints whether its window was the active one when the menu closed, and the cause is known from a run in which it failed
- 2026-12-25T04:28Z checked: The fault is repaired, or the test begins only once its window is active; ten runs in a row on macOS 27 pass
- 2026-12-25T05:18Z Read and accepted by the coordinator: the test's own poster lost the release of the mouse button now and then on macOS 27, the app and the framework were right. It is in the fifteenth joint tree, whose whole run includes the macOS jobs.
- 2026-12-25T05:52Z done

## Result

On main in 94b4a29bf and the commits around it: macOS 27 now and then never takes the mouse release that the test posts. The app and the framework were right, and the test's own poster is repaired; kit run 51730465945 and desktop run 51732877608, read job by job.
