---
id: T109
title: The desktop always takes priority: no app can crash, stall or take over the shell (D86)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T00:26Z
---

## Goal

D86 (owner, 2026-12-17): "It's all about predictability. A single app should never be able to crash or take over the DE. The DE itself always takes priority." First a design (Q201) that names each way an app could break that today or later, and what holds against it: no app code in the compositor's or the shell's process (the menu bar gets an app's menus as data, D80); the shell never waits on an app to draw a frame or answer input; the compositor and shell ahead of apps for processor, memory and graphics time, and the last to be stopped when memory runs out; an app that floods requests, opens windows without end or holds a grab; the return to the desktop (D84). Resource limits are the base system's, so that part is agreed with the OS coordinator. Each guarantee ends as a check that tries to break it.

## Done when

- [ ] A design that lists the ways an app could crash, stall or take over the desktop, with what holds against each, put to the owner (Q201).
- [ ] A check for each guarantee, run against a deliberately hostile app (spinning, leaking, flooding, grabbing, never answering).
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:26Z The owner, 2026-12-17, of the guiding principles: "Actually yeah, all of these are meant more for the OS coordinator." The principle, its open question and the design put to the owner go to the OS coordinator (T114). This task is narrowed to what is built in the compositor, the shell and the app framework, following that design; its first Done-when item (the design or proposal put to the owner) moves to T114.
