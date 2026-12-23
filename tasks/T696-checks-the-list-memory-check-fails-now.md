---
id: T696
title: Checks: the list memory check fails now and then with nothing leaked
status: in-progress
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T09:02Z
---

## Goal

The check for a list that leaks when it is closed fails only for a leak.

lifetime.sway.list-cycles opens and closes a list 30 times and compares the process's private memory after the 10th and the 30th close. In 51 readings of the last runs the growth is mostly 0.3 to 0.9 MB, but at times 1.1 to 2.1 MB, once 4.0 MB, and on 2026-12-23 4.4 MB, over its room of 4 MB (run 51287451091, a branch that touches nothing of this).

In that reading nothing had leaked: what the native side has in use grew by 0.17 MB and the script's heap by 0.03 MB, as in every other run. The rest is free memory the allocator held at one reading and had given back at the other.

## Done when

- [ ] The verdict is on what is in use (the native allocations in use and the script heap), which the check already prints, with a bound set from the kept runs and argued in kit/docs/ci.md; the private memory stays in the line as a figure
- [ ] Seen to fail with the fault it was written for (each list's scratch tree kept, T541), and to pass in ten runs at 2 and at 4 processors
- [ ] The other memory cases of the same part (cycles, rest) looked at for the same weakness, with the figures of the kept runs

## Log

- 2026-12-23T09:00Z started
- 2026-12-23T09:02Z 49 kept readings of each case, from build/kc.
  - list-cycles: private memory grew by 0.3 to 4.4 MB, what is in use (the allocator's count and the script heap) by 0.2 to 0.8 MB.
  - cycles has the same weakness: its late growth reached 7.8 MB of a room of 8 MB with in use down by 0.7 MB. Its verdict on growth is changed too; its bound over the start stays on private memory (11.0 to 21.8 MB of 34).
  - rest judges what the machine holds on purpose: -0.1 to 4.7 MB of a room of 16. Left as it is.
  - One room for both, 2 MB over 20 closes. Branch kit/t696-list-cycles, one remote job started: ten runs on 2 and on 4 processors, then each of T541's two faults put back, three runs each.
