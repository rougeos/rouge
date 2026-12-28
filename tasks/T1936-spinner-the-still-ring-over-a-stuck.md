---
id: T1936
title: Spinner: the still ring over a stuck window fades with Reduce Motion on
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-28T19:54Z
parent: T1609
---

## Goal

While a window does not answer, the compositor draws a turning ring over it. With Reduce Motion on, the ring stands still, and it appears and goes at once.

It should fade in and out in its place, as our other signs do with Reduce Motion on (kit/docs/motion.md: fades of at most 180 ms).

Found while the standard spinner was made (T1609).

## Done when

- [ ] With Reduce Motion on, the ring over a window that does not answer fades in and out in its place, and does not turn
- [ ] A check sees the fade, and sees no turning

## Log

- 2026-12-28T19:32Z started
- 2026-12-28T19:32Z t2315-between-people: begun, on kit/t1936-still-ring from kit/joint-65.
  - kit-coordinator (#16992): the ring stands still, with one fade in and one fade out of 180 ms, and nothing runs in between.
- 2026-12-28T19:54Z t2315-between-people: built (Ring in src/frames.rs) and run in gh-52370345397 on 4ec9181: 580 unit tests and clippy both ways are clean.
  - With Reduce Motion on the ring comes and goes by a fade in its place on both renderers, does not turn, and no frame is drawn while it is there.
  - Two lines of the check were red by the check's own arithmetic (the test painter's ring covers what is under it). Repaired, and running again with four faults as gh-52373224058.
