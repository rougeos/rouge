---
id: T1377
title: Renderer: on a real graphics card, what is asked for reaches the screen within one refresh
status: in-progress
owner: t258-painter
area: kit
created: 2026-12-24
updated: 2026-12-24T10:05Z
parent: T820
---

## Goal

The first reading of our windows' frames on a computer with a real graphics card says that a frame reaches the screen later than it could, with the processor nearly at rest, and later still beside a second window that moves in the same app.

It looks like waiting in turn, and not like too much work.

What that reading does not say is how often a window draws that moves by itself, as in a scroll or a menu. That can be every refresh all the same. So the first thing is a reading of both, apart.

Then the cause, shown by a reading and not by a guess, and the repair where the cause is: in the renderer, in the framework or in the compositor.

The readings of that computer stay out of this page and of every tracked file.

## Done when

- [ ] The cause is shown: with it taken away the same reading changes, and with it put back it returns
- [ ] On the computer that showed it, one, two and three windows of one app that move by themselves draw at each refresh, and what a press asks for is on the screen within one refresh more than the least that the compositor allows
- [ ] A check holds it without that computer, or the page says why none can
- [ ] What a second graphics driver does is known, on the laptop

## Log

- 2026-12-24T09:55Z Begun. First a correction of what is known: the reading that opened this task had the first window wait for each frame to be on the screen before it asked for the next, so it gave the time from asking to the screen, not how often a moving window draws.
  - Next is a pack that reads the two apart, for one, two and three windows, in one run of about two minutes; tried on a hosted runner under our compositor first.
- 2026-12-24T09:55Z reworded the title; it was: Renderer: on a real graphics card, windows that move draw once each refresh
- 2026-12-24T09:55Z reworded the goal; it was:
  - The first reading of our windows' frames on a computer with a real graphics card says that an app's window moves at only a part of the screen's refresh rate, with the processor nearly at rest. A second window that moves in the same app slows both.
  - It looks like waiting in turn, and not like too much work. Everything that moves in our apps is less smooth than the screen allows for as long as this stands: scrolling, menus, windows' own motion.
  - First the cause, shown by a reading and not by a guess. Then the repair where the cause is: in the renderer, in the framework or in the compositor.
  - The readings of that computer stay out of this page and of every tracked file.
- 2026-12-24T09:55Z reworded item 2 of 'Done when'; it was: On the computer that showed it, one moving window draws once each refresh, and so do two and three of one app
- 2026-12-24T09:55Z reworded item 4 of 'Done when'; it was: What a second graphics driver does is known, on the laptop, and what a press takes to its picture is no longer than before
- 2026-12-24T10:05Z The goal's first paragraph now says without a figure what the reading showed, as agreed with the OS coordinator.
