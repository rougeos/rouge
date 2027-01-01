---
id: T2975
title: Menus: after the arrow is left, the row under the pointer is highlighted late now and then
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T02:46Z
parent: T1543
---

## Goal

In a menu longer than its room, resting on the arrow scrolls the rows. When the pointer then goes to the middle, the scroll stops and the row under it is highlighted.

Twice in the last days the check found the picture still changing 0.8 to 1.3 seconds after the pointer had left (long.surface.rest-top-and-leave, x86_64, runs 52987322341 and 53029019503).

What changed was exactly one row high, at the place where the pointer rests. So the rows stood still, and it is the highlight that came late, or moved.

## Done when

- [x] How long the highlight takes after the pointer has left the arrow is measured, as the median and the worst of many tries, and why it is late when it is
- [x] If a person can see it, it is repaired, with a check that is red without the repair; else the check judges the rows alone

## Log

- 2026-12-31T20:36Z started
- 2026-12-31T20:36Z Measuring on hosted runners: the one step, many times, a picture every 50 ms after the pointer has left the arrow; surface and window, x86_64 and arm64, with and without load.
- 2026-12-31T21:03Z First figures, 150 tries each, surface path: the highlight is final 0.05 s (median) after the pointer has left on arm64, 0.35 s on arm64 under load, and 0.40 s on x86_64 with 95th percentile 1.45 s and worst 2.05 s. The highlight also goes out for about 0.3 s while the list moves to its whole row. Traced runs are going.
- 2026-12-31T21:35Z Reproduced on x86_64 in a surface of its own: 19 of 150 tries fail as the check did (highlight back at 1.3 s), 1 never got it back in 4 s; window: 0 of 600.
  - The events: the pointer lights the row at once, the list glides one row to rest and carries that row off, and the row that arrives is told only 1 s later though the list is still from 0.22 s. Suspect: the popup's wake that ends the renderer's hover hold is lost. A traced build is running to show it.
- 2026-12-31T22:26Z Cause, from a traced run: the renderer's frame that ends the hover hold queues the new row's hover, and a popup asks for no frame to handle what its own frame queued (a window does), so it waits until something else draws the popup: about 1.3 s or 2 s, or never. A small renderer patch is written (kit/patches/rune/proposed/popup-queued-input-gets-a-frame.patch) and is being measured.
- 2026-12-31T23:18Z The first patch did not repair it (24 of 150 still slow): the frame callback the popup waits for came only 1.1 s later, since the frame had changed nothing. Second patch: the popup handles what its frame queued at once (kit/patches/rune/proposed/popup-hears-what-its-frame-queued.patch); measuring.
  - A check is written (long.surface.left-lit, 40 leaves in a popup): red without a repair on x86_64 in 6 of 6 sessions, 2 to 9 of 40 unlit; on arm64 in 1 of 3.
- 2027-01-01T00:02Z Repair measured, x86_64 and arm64, built with the proposed renderer patch: 0 of 240 leaves unlit on each (without it 26 of 240 on x86_64, 1 of 120 on arm64); 150 full tries on x86_64 all final at 0.35 s, median and worst (without: 0.40 s median, 2.05 s worst). long-menus, overlay-surfaces, shell-menus and slow-press: 325 passed, none failed, on both.
  - Branch kit/t1543-late-highlight, head d1972106af. The patch is not in the renderer pin: left.lit stays red until it is carried on the fork and the pin moves.
  - Seen besides: the highlight still goes out for about 0.3 s, by design of the renderer, while the list comes to rest, and comes back on the row that arrived under the pointer.
- 2027-01-01T00:04Z assigned: kit-coordinator
- 2027-01-01T00:04Z The repair is read by the coordinator and is a commit on our renderer fork (9a0fbdb4). The pin and the new check are one commit on kit/t2975-pin (e541f01607), on top of build 88.
  - With the patch: 0 of 240 tries left the row unlit, on each processor. Without it: 26 of 240 on x86_64, 1 of 120 on arm64.
  - Its whole run on both processors is going (53059491209). Green, it joins build 88.
- 2027-01-01T00:34Z Joined to build 88 (204c81e541) with the renderer's new pin. The build's whole run on both processors covers it.
- 2027-01-01T02:46Z checked: How long the highlight takes after the pointer has left the arrow is measured, as the median and the worst of many tries, and why it is late when it is
- 2027-01-01T02:46Z checked: If a person can see it, it is repaired, with a check that is red without the repair; else the check judges the rows alone
- 2027-01-01T02:46Z done

## Result

On main with the 88th desktop build (ab0611d25c). The row under the pointer is lit as soon as a long menu rests: 0 of 240 tries late on each processor, 26 of 240 on x86_64 before. Not tried on a real computer.
