---
id: T421
title: Memory: where an app's 85 MB go
status: in-progress
owner: t451-window-align
area: kit
created: 2026-12-22
updated: 2026-12-23T20:38Z
---

## Goal

Know where an app's memory goes before cutting it.

From the weekly performance review (T389): the first app costs 156 MB, each further one 85 to 89 MB, the Tasks app 146 MB; the JavaScript heap is 7 MB of it. A desktop of five shell pieces and two apps is about 670 MB at that rate before anything is open.

A measurement first: one app's memory by mapping (the JavaScript runtime, the renderer, fonts, the accessibility bridge, the text tables), for an app and for a shell piece, then the cuts it shows, ranked.

## Done when

- [ ] A table of one app's and one shell piece's memory by what holds it, measured on the image's own build, in kit/docs.
- [ ] The cuts it shows, each with what it would save and cost, placed in the plan or left with a reason.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T20:21Z assigned: t451-window-align
- 2026-12-23T20:22Z started
- 2026-12-23T20:26Z Started. The plan, and what is taken from others and not measured again:
  - Two readings of the demo, the Tasks app and the desktop's own program: by mapping (what each kind of memory costs), and by holder (a small sampler keeps the call stacks of the allocations still held). The bench is kit/tests/bench/memory.py on kit/t421-memory, first run gh-51430440229 (arm64).
  - From T522: the C library's further pools, with two pools against none, 39 MB of 91 in Messages on arm64, 2 of 52 on x86_64 (runs gh-51425256223 and gh-51425269448).
  - From T581: a node's slot is 3,464 bytes, in a table whose size is a power of two.
  - From T323: on the test PC the graphics drivers are about 108 MB shared out of a piece's 291.
  - Hosted runners' figures are a trial. The table for the page is to come from the image's own build.
- 2026-12-23T20:38Z First reading, a trial on a hosted runner (arm64, gh-51430440229). Private memory at rest: Tasks 148 MB, the demo 69 on the CPU painter, the desktop's own program 146.
  - What holds it, found with the sampler:
  - Freed memory the C library keeps: 33 to 36 MB in Tasks, 38 in the demo, 51 to 52 in the desktop's program.
  - V8's space for new objects: 33 MB in Tasks, 5 in the desktop's program.
  - The software GPU, in use: 50 MB in the desktop's program, under 1 in an app.
  - Next: which settings give it back and at what cost (gh-51432815013), then the same tables on the dev image's own build, which can be read from its registry with no login.
