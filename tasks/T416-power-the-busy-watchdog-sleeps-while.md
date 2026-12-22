---
id: T416
title: Power: the busy watchdog sleeps while there is nothing to watch
status: in-progress
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:16Z
---

## Goal

An idle app of ours wakes 38 times a second; the reference is 2.6 to 4.

Found by the weekly performance review (T389, kit/docs/perf-review/2026-12-22.md): the thread that watches for a busy app sleeps 20 ms in a loop whatever the state, in every process of ours: each app and each piece of the shell. On a desktop with five pieces and one app that is about 200 wake-ups a second with nothing happening, which keeps processor cores out of their deeper idle states.

Sleep and power are the one thing the project does not compromise on (D119), so this comes ahead of speed work.

The change: the thread waits while no script runs on the interface thread and no event waits for the app, is woken where those states are set, and polls only while armed.

## Done when

- [ ] An idle app's wake-ups a second are back within the reference, measured the same way as the review, for an app and for a shell piece; a check holds the figure.
- [ ] A stall is still noticed as fast as today: the busy checks pass, and one new check covers a stall that begins while the watcher is parked.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:16Z started
