---
id: T073
title: Entry switches: late first visits since the glide landing
status: in-progress
owner: reliability agent
area: kit
created: 2026-12-17
updated: 2026-12-17T06:37Z
---

## Goal

The conformance check canvas.switch (58 switches between canvas entries, the time from the press to the frame that shows the entry) was at a median of 0.76 frames with one late switch (7 frames) on the tree before the landing of 2026-12-17 (c52d592: renderer pin 247f801a5, the freeze fix with its ping and app-gone hook, list D, the glide fix, the Space press). On the landed tree, four runs: median 2.5 (worst 17 frames, another suite compiling beside it), 0.88 (worst 4, pass), 1.2 (worst 17) and 1.1 (worst 17), the late ones being first visits to an entry (10 to 17 frames), on a machine at a load of about 4 from other agents' runs. Decide whether the landing made first visits slower or whether it is the machine: run the check on the tree before (a1c909e) and on main, interleaved, at least five runs each under the same load, and compare medians and worst cases. If it is real, find which commit (the ping and the busy watchdog on the event path are the first suspects; the dev worker's change to which saves are timed is the second) and fix it.

## Done when

- [ ] Before and after, interleaved runs, with the numbers.
- [ ] If real: the cause and a fix; if not: what makes the check unsteady, and the check made steady.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T06:37Z started
