---
id: T2425
title: Compositor: a desktop that hangs in front of a person starts again by itself
status: queued
owner: t2411-drag-stop
area: kit
created: 2026-12-28
updated: 2026-12-28T15:57Z
parent: T114
---

## Goal

Today the service manager watches the compositor only while nobody is there (T1552). If it hangs while a person uses the computer, the picture stands still, or is black, until they hold the power button.

It should be ended and started again by itself. The apps lose their windows, as after a crash, and the desktop then offers to open them again (T1806). The new session starts locked.

D173 asks for a watch for the whole time. The base's coordinator raised it on 2026-12-28.

The time must be long enough that slow work never sets it off: a slow disk, a graphics card that starts anew, a computer with too little memory. A first guess is 30 seconds while somebody is there, with a sign of life each 10 seconds; the 5 minutes while nobody is there stay, as they let the computer rest.

## Done when

- [ ] The longest time the compositor's loop goes without turning is measured: in the whole check, at a start, at a change of screens, after a sleep and on a busy machine
- [ ] The unit is watched for as long as the compositor runs, with a time that is at least four times the longest one measured
- [ ] A check stops the compositor while somebody is there, and sees it ended and started again, locked; a fault takes the sign of life away
- [ ] specs/34-session.md says it, and the base's test of the session has it

## Log

- 2026-12-28T15:57Z assigned: t2411-drag-stop
- 2026-12-28T15:57Z Given to t2411-drag-stop, after T2411. The base needs no change for it: the compositor asks for the time itself. First the measurement of its loop, then the watch.
