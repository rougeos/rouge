---
id: T2645
title: Compositor: the menu bar hears of a new keyboard layout at once
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T22:09Z
parent: T2485
---

## Goal

After a keyboard layout was added in Settings, the menu bar could show it only at the next key press or movement of the pointer.

What the compositor wants done "soon" waited for the next event of any kind when it was asked for at the end of a turn of its loop. Seen once as a red check on main's run of the 74th build (52589163522): the bar was told more than three seconds late.

## Done when

- [x] Whatever is to be done soon is done without another event, in every place that asks for it
- [x] A check that is quiet before the change is red without the repair, on both processors

## Log

- 2026-12-29T19:35Z started
- 2026-12-29T19:35Z The repair is on kit/joint-76: everything that is to be done soon also wakes the loop (Comp::soon), in the six places that ask for it. The check is made quiet before the change, and its proof with the fault put back is running on both processors.
- 2026-12-29T19:40Z Proof on arm64 (gh-52595606453): with the repair the bar is told after 0.11 s, five times of five; with the fault put back it is red, five times of five. The other steps that this touches, the unit tests and clippy are green. x86_64 is running.
- 2026-12-29T19:46Z checked: Whatever is to be done soon is done without another event, in every place that asks for it
- 2026-12-29T19:46Z checked: A check that is quiet before the change is red without the repair, on both processors
- 2026-12-29T19:46Z x86_64 is the same (gh-52595639447): green five times, red five times with the fault. It lands with the 76th build.
- 2026-12-29T22:09Z done

## Result

On main with the 76th (cbe2a7b0b6). The compositor does at once what is to be done soon, without waiting for a key or the pointer; checks red without it on both processors.
