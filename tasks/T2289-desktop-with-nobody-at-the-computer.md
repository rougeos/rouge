---
id: T2289
title: Desktop: with nobody at the computer, nothing of ours wakes it
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T02:40Z
parent: T2274
---

## Goal

A computer that nobody uses should rest. On a real computer the base's readings found programs of ours that go on waking with nothing drawn: the compositor at the display's own rate, the menu bar once a second, and in every app with a window a timer of the renderer every two seconds.

Each is small, and together they keep the processor from its deep rest, which is what decides how long a battery lasts in standby and in light use.

T416 already brought an app at rest to no wake-ups by the framework itself. This is the rest of it.

## Done when

- [ ] With nobody at the computer and nothing drawn, the compositor asks for no refresh of the display and nothing of it wakes at the display's rate
- [ ] The menu bar wakes at the turn of the minute, after a wake from sleep and after a change of the time, not every second
- [ ] The renderer's timer in every app with a window stops after a time without input and while the screen is dark, and starts again with the next frame
- [ ] A check counts the wake-ups of the desktop's programs at rest and is red when one is added
