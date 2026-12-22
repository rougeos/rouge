---
id: T440
title: Prototypes: a click declined right after another (x86_64, once on main)
status: in-progress
owner: click agent
area: kit
created: 2026-12-22
updated: 2026-12-22T06:39Z
---

## Goal

A check of the canvas's prototypes failed once on main, on x86_64 only: in the "screen corners" prototype, a click on a control was declined right after a click on another one ("target declined action click at revision 6"), and the script stopped there, so the rest of that part was not run.

Seen on main's kit run 50980107498 (8af969d2), job behaviour-1 (x86_64). The same tree passed that shard on x86_64 forty minutes earlier (run 50976026007) and on arm64 in the same run. The check sends the two clicks with no wait between them.

Two things to find out: why a click is declined at that moment (the control being rebuilt by the first click, and whether a person's click could be lost the same way), and whether the check or the control is what is wrong.

## Done when

- [ ] The cause is named: what declined the click, and whether a person's second click right after a first can be lost the same way.
- [ ] Fixed where it belongs, with a check that was seen to fail first (the two clicks back to back, many times).
- [ ] A part whose script stops on an error says which of its checks were not run.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T06:28Z started
- 2026-12-22T06:32Z Read the failed job's log once.
  - The script stopped at the first step of the corners loop: a press on the radius 10 segment, then at once a press on the top bar's Items clear the curve segment, by the inspect interface.
  - The components stage went on with its other parts and ended failed (exit 1) with 397 PASS and 0 FAIL: nothing in the table says that the prototypes script stopped.
- 2026-12-22T06:32Z Found what declines the click.
  - The top bar control is disabled while the corner is Square (isDisabled={corner === square} in the prototype), and the first press is what enables it.
  - The inspect act only queues the press in the renderer and answers at once. The renderer runs the press in its next frame and hands it to the app; the app's answer (the commit that checks radius 10 and enables the bar) comes later.
  - Between those two moments the renderer has nothing pending, so the revision check passes, and the bar's segments are still disabled in its tree: the renderer's accessibility action refuses a press on a press-disabled node (Unsupported), which reaches us as target declined action click.
  - Our backend retries only a stale revision, so the refusal ends the script.
- 2026-12-22T06:36Z Reproduction on the remote build machine (arm64, idle), 30 tries a gap: real pointer clicks on radius 10 then a top bar segment, 60, 110, 160, 260 and 460 ms apart: no second click lost. The app enabled the bar 48 to 68 ms after the first click, as read by polling the tree. The inspect presses back to back: 0 refusals in 60. Now: the clicks in one write, and the same with every core busy.
- 2026-12-22T06:39Z assigned: click agent
