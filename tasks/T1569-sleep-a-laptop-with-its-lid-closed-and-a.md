---
id: T1569
title: Sleep: a laptop with its lid closed and a monitor connected
status: queued
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-29T19:01Z
blocked: Waits for T985, the second screen, and then for a real laptop
parent: T985
---

## Goal

A laptop with its lid closed does what a person expects when a monitor is connected.

D135 says that a closed lid always sleeps, with no exception. The desktop now learns to draw on several screens (T985), so a laptop can soon be used at a desk with its lid closed, if we allow it.

## Choice

May a laptop stay on with its lid closed while a monitor is connected?

Today a closed lid always sleeps (D135, your answer of 14 December: "Always sleep, but we will probably expose a setting at some point to be able to exclude some specific agents."). Monitors were not part of that question.

The desktop is now learning to draw on several screens. With today's rule, a laptop on a desk has to stay open to use its monitor.

A Mac stays on with its lid closed when a monitor and the charger are both connected. It sleeps when either one goes, so it never runs in a bag. I recommend the same, with sleep within 5 seconds.

Without a monitor nothing changes: a closed lid sleeps.

Not urgent: the second screen itself is some way off.

1. As on a Mac: it stays on while both the monitor and the charger are connected
2. It stays on while a monitor is connected, on battery too
3. A closed lid always sleeps, as decided

Lean: 1

## Answer

- 2026-12-26T11:35Z option 1: As on a Mac: it stays on while both the monitor and the charger are connected

## Done when

- [x] The owner's answer is recorded as a decision that refines D135
- [ ] The base does it: the lid's rule knows of a connected monitor and of the charger, and the computer sleeps within 5 seconds once the condition ends
- [ ] Tried on a real laptop, unplugging the monitor and the charger with the lid closed

## Log

- 2026-12-25T23:12Z asked: May a laptop stay on with its lid closed while a monitor is connected? Today a closed lid always sleeps (D135, your answer of 14 December: "Always sleep, but we will probably expose a setting at some point to be able to exclude some specific agents."). Monitors were not part of that question. The desktop is now learning to draw on several screens. With today's rule, a laptop on a desk has to stay open to use its monitor. A Mac stays on with its lid closed when a monitor and the charger are both connected. It sleeps when either one goes, so it never runs in a bag. I recommend the same, with sleep within 5 seconds. Without a monitor nothing changes: a closed lid sleeps. Not urgent: the second screen itself is some way off. (1: As on a Mac: it stays on while both the monitor and the charger are connected; 2: It stays on while a monitor is connected, on battery too; 3: A closed lid always sleeps, as decided)
- 2026-12-26T11:35Z answered: option 1 (As on a Mac: it stays on while both the monitor and the charger are connected)
- 2026-12-26T11:36Z checked: The owner's answer is recorded as a decision that refines D135
- 2026-12-26T11:36Z The owner's answer is D427: a laptop stays on with its lid closed while both the monitor and the charger are connected, and sleeps within 5 seconds when either one goes.
  - Read in the login service's source: its settings cannot say this. As it comes, it keeps a laptop with a monitor awake on battery too. No image of ours changes that today.
  - How it is meant to be built: a closed lid sleeps in every case, and a small part of ours holds that back only while both are connected.
  - It is built when the desktop draws on a second screen (T985), and tried on a real laptop.
- 2026-12-29T19:01Z blocked: Waits for T985, the second screen, and then for a real laptop
