---
id: T1515
title: Image: Kit's fourteenth desktop build
status: done
owner: t1335-pin
area: os
created: 2026-12-24
updated: 2026-12-25T02:46Z
parent: T1335
---

## Goal

Kit's fourteenth desktop build (4380ce657) in our image, after the thirteenth has landed (T1496).

What it brings: a session is ready as soon as its shell is on the screen, without the two seconds it waits today at every start (T1505). An app that stops reading for a while is not cut off (T1486), a blur costs the graphics card less (T1507), and what an app answers is on the screen one refresh sooner (T1390).

## Done when

- [x] The pin and the renderer's pin are moved, the power service's file says that it shows nothing, and a full run is green
- [x] On the test PC no start of the session waits for a program that shows nothing (T1505)
- [x] On the test PC the desktop looks and answers as with the build before

## Log

- 2026-12-24T23:15Z Prepared on base/desktop-pin14 (on pin13's head), nothing pushed: pins at 4380ce657, node-host's crate digest (the compositor's is unchanged), rouge-power.shell says shows = no, service-check learns the word (two new cases; service-check-test 201 passed), and G3 reads the compositor's READY=1 line: sent, and not at the bound.
- 2026-12-24T23:20Z To go with the build after this one (Kit's fifteenth, T1511): the session's units get 20 s for their start, since a start without a graphics card may wait 10 s for one.
- 2026-12-24T23:52Z Main (9f3a8d1d1) merged into base/desktop-pin14, with T1518 and T1508's first three items on it; local checks and the lint job's self-tests pass. Nothing pushed; waiting for the word after T1317.
- 2026-12-25T00:10Z base/desktop-pin14 merged origin/main (ab7a8fe60) and is pushed at 91840365d, once, with no job word; one full run, 51691765923, is in progress.
- 2026-12-25T01:25Z Run 51691765923 (91840365d) is green.
  - 259 tests: 253 pass, 6 recorded (O27, F8, T10, G4, D2, V1), the same set and results as main's run 51691488671.
  - G3: READY=1 sent 826 ms after start, every shell process in, not at the bound. The lock check without --start open passes.
  - Files' first frame: 0.98 times the reference build's on the same runner (main's run: 0.99).
  - Enabled units and initramfs file lists are identical to main's.
- 2026-12-25T01:29Z checked: The pin and the renderer's pin are moved, the power service's file says that it shows nothing, and a full run is green
- 2026-12-25T01:29Z The coordinator counted the run: 251 pass, 6 recorded as on main, none failed; its pictures of the desktop and the launcher are right. Landed on main. Items 2 and 3 are looked at on the test PC with main's lab image.
- 2026-12-25T01:53Z The two test images' file lists compared, main at ab7a8fe60 against 91840365d: 69,655 and 69,657 entries, none removed.
  - Added: only the fwupd-refresh.timer drop-in (T1508, ours).
  - Changed: the shell's app.mjs, kit-system, kit_node_host.node, source-commit, rouge-compositor, rouge-power.shell, rouge-accounts.service, the mpris-proxy drop-in.
  - No new unit, and the compositor's source adds no Wayland global.
- 2026-12-25T02:46Z checked: On the test PC no start of the session waits for a program that shows nothing (T1505)
- 2026-12-25T02:46Z checked: On the test PC the desktop looks and answers as with the build before
- 2026-12-25T02:46Z done

## Result

On main (e16f0e3ff), its run there read: 251 pass, 6 recorded, none failed.
On the test PC every one of 22 session starts was ready when the last part of the shell was in, none at the two-second bound.
The desktop, the launcher and an app from Flathub started by keyboard look and answer as before.
