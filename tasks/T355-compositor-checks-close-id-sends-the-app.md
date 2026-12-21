---
id: T355
title: Compositor checks: 'close ID sends the app its close request' reads the count before the close can arrive
status: done
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-21T15:59Z
---

## Goal

A check of our compositor races on its own request.

The GLES pass's check 'close ID sends the app its close request' failed once on 2026-12-21 (desktop run 50823478012, first attempt, on a branch that does not touch it). It reads the app's close count right after asking for the close; its own message, read a moment later, shows the close had arrived. The second attempt passed.

Same kind as T348: a check that fails by timing costs a re-run each time and teaches people to re-run.

## Done when

- [x] How often it has failed: the desktop workflow's runs of the last days read for this check, on both renderers
- [x] The check waits for the close to arrive, to a bound, and fails with what it saw at the bound; seen to pass 20 times in a row under load
- [x] The other checks in that file that read a count right after a request are listed, and fixed the same way where they race

## Log

- 2026-12-21T15:22Z started
- 2026-12-21T15:26Z Branch kit/t355-close-check from origin/main f7cc6bf0.
  - How often: the desktop workflow's 88 runs since 2026-12-19 (12 failed, 3 run again), each failed attempt's log read.
  - 'close ID sends the app its close request' failed 2 times, both GLES: 50776389460 on main, and 50823478012's first attempt.
  - Of the other failures, 9 failed before the checks (clippy, the development packages, a missing command) and 1 at a timeout; 1 failed on pieces (T253, 2026-12-19, since fixed).
  - Another check raced 3 times, all GLES: stuck S1, 'a client holding a popup grab that stops answering' (50765731606 first attempt, 50773801342, 50800272469). It is a different kind: the popup is dismissed as it opens ('ok done 1'), not a count read early, so it is reported to the coordinator, not fixed here.
  - The cause of the close race: the control socket answers 'close' before the compositor flushes the client's events, and the probe's 'pings' reads its counts without reading the connection first. So a count read right after a request can predate the event. The compositor is not at fault.
- 2026-12-21T15:37Z A correction to the earlier entry: the 2026-12-19 pieces failure (50470392788) was on an early T253 branch; I did not check that it is fixed, only that it has not failed since.
  - The fix, in the checks only (commit 4678d757, pushed; desktop run 50836025564). Four reads now wait for the event to arrive, to a 3 s bound, then judge what they read and print it:
  - stage1, close: wait for a close, then exactly one.
  - stage1, a press pings: wait for the ping, then exactly one.
  - stage1, the ping limit: after the same 0.2 s, wait for the first ping, then exactly one.
  - stuck, pass 2 fault 2: wait for the click's ping before its bind is destroyed, and for the second ping. This one failed in a local full suite on 2026-12-21 (0 -> 2: the first ping was counted late).
  - Under load (4 busy loops beside them, GLES), stage1 passed 20 of 20 with the new check, run alongside the old one; the old one passed 20 of 20 too, so local load does not reproduce the CI race. The stuck step passed 5 of 5 on each renderer (1 -> 2 every time).
- 2026-12-21T15:37Z checked: How often it has failed: the desktop workflow's runs of the last days read for this check, on both renderers
- 2026-12-21T15:37Z The other reads of a count right after a request in headless-check.py:
  - Fixed above, they could fail early: stage1's press ping and ping limit; stuck's pass 2 fault 2.
  - Already waited to a bound: server_frames' close button (two places).
  - Checks that nothing came (closes 0 after a release outside, after a close only logged, and after presses on a popup; no ping for a move with serial 0). Read early they can only pass, never fail, so they are left as they are.
  - The probe's other counts (configures, states, keys, kfocus, pointer, serial, popup-done, order, scale-told, layer-size) read the connection for 50 to 100 ms first, a fixed grace. None failed in the 88 runs; left as they are.
  - 'pings' alone reads with no grace: that is why the close raced.
  - Not fixed here: stuck S1, the popup dismissed as it opens on GLES (3 failures), a different race; sent to the coordinator.
- 2026-12-21T15:37Z checked: The check waits for the close to arrive, to a bound, and fails with what it saw at the bound; seen to pass 20 times in a row under load
- 2026-12-21T15:37Z checked: The other checks in that file that read a count right after a request are listed, and fixed the same way where they race
- 2026-12-21T15:59Z Desktop run 50836025564 green on its first attempt, head 4678d757. Ready to land.
- 2026-12-21T15:59Z Landed on main as 1ec30ed8 (branch head 4678d757, desktop run 50836025564 green on its first attempt; checks only). The agent read the workflow's 88 runs since 2026-12-19: the close check failed twice, both on GLES; another check, the stuck step's S1, failed three times on GLES by a different race, filed apart.
- 2026-12-21T15:59Z checked: How often it has failed: the desktop workflow's runs of the last days read for this check, on both renderers
- 2026-12-21T15:59Z checked: The check waits for the close to arrive, to a bound, and fails with what it saw at the bound; seen to pass 20 times in a row under load
- 2026-12-21T15:59Z checked: The other checks in that file that read a count right after a request are listed, and fixed the same way where they race
- 2026-12-21T15:59Z done

## Result

Four checks of the compositor wait for the event they count, to a bound, instead of reading the count at once. Landed as 1ec30ed8; passed 20 of 20 under load.
