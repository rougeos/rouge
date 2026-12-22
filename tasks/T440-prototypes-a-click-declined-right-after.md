---
id: T440
title: Prototypes: a click declined right after another (x86_64, once on main)
status: in-progress
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T06:28Z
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
