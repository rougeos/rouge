---
id: T2211
title: Desktop: a menu bar that hangs is started again
status: in-progress
owner: t2211-hung-bar
area: kit
created: 2026-12-27
updated: 2026-12-28T03:10Z
blocked: On main. Left is one look on an image that has the forty-eighth: a real sleep, and a real graphics card at work, end nothing
---

## Goal

If the desktop's own program crashes it comes back. If it hangs, the menu bar, the launcher and the notifications stay stuck until the person signs out.

The step is written and not built: `kit/docs/proposals/desktop-program.md`, "The order", step 4.

## Done when

- [x] A desktop's program whose drawing thread has not answered for a set time is ended and started again, and the menu bar and launcher are back; the time is measured and written down
- [ ] Never while it works: a slow start, a sleep, a debugger's stop and a loaded computer end nothing
- [x] A check that stops the thread, seen failing first

## Log

- 2026-12-27T22:34Z started
- 2026-12-27T22:34Z assigned: t2211-hung-bar
- 2026-12-27T22:34Z started
- 2026-12-27T22:49Z Plan answered by kit-coordinator: measure first. Probe at 5c355f4c8 (temporary); hosted jobs gh-52183633397 (arm64) and gh-52183644149 (x86_64) started.
- 2026-12-27T22:50Z Plan accepted: the program watches itself with one small thread that needs none of its locks, asks once in ten seconds at rest, and ends the program when nothing answers. The two limits are measured first, on both processor types.
- 2026-12-28T00:00Z Measured (hosted arm64 and x86_64): longest standstill at start 10.9 s with every core busy, 190 ms after the first frame. Limits to build: 60 s until the first frame, 10 s after. Not measured: real GPU, suspend, dark screen.
- 2026-12-28T00:04Z Built at 1917b244f (hung.rs, kit.endsWhenHung, hung.py in part hung-program, shard 10). First hosted job: gh-52192156532.
- 2026-12-28T00:18Z First hosted run of the new check: 9 rows pass; 3 broke off only because the job had not built the test window's bundle. Now: the clean run gh-52193886162, faults gh-52193896567 (never ends; app not asked; counts clock time) and gh-52193907076 (limit 7.5 s; start limit 10 s; needs a frame).
- 2026-12-28T00:46Z The faults found a fault in the check: its hold could begin inside the start's question (60 s), so the 8 s rows proved nothing; and the 1 s timer slack stretched each tick to about 3.5 s. Both mended at 70b789b42 (slack at rest only, holds of 9 s). Rerun: clean gh-52197338308, faults gh-52197348419 and gh-52197358709.
- 2026-12-28T01:14Z Each of the six faults turned its own row red (gh-52197348419, gh-52197358709); clean 12 of 12 (gh-52197338308). Main merged; the whole kit run with x86_64 pushed at d4e8b8d1a.
- 2026-12-28T01:35Z Read whole by the coordinator and accepted. Before it lands its check gets shorter: with it, one of the ten shards takes minutes longer than all others, and nearly all of that is waiting.
- 2026-12-28T02:01Z Side by side (c273655f0): 6 clean runs on each type, 71 to 79 s each (gh-52203500870, gh-52203521421); each of six faults red (gh-52203539586). Whole run 52200754552 green on both types, before the short check. Still open, for a real computer: a graphics card's driver standing still, and a real sleep. A debugger was not attached in a check: the traced case is a unit test, the stop is SIGSTOP.
- 2026-12-28T02:01Z checked: A desktop's program whose drawing thread has not answered for a set time is ended and started again, and the menu bar and launcher are back; the time is measured and written down
- 2026-12-28T02:01Z checked: A check that stops the thread, seen failing first
- 2026-12-28T03:09Z On main (3631de379): a piece of the desktop's program that does not answer for ten seconds ends itself and is started again. Left is the second item: a real sleep and a real graphics card, on an image.
- 2026-12-28T03:10Z blocked: On main. Left is one look on an image that has the forty-eighth: a real sleep, and a real graphics card at work, end nothing
