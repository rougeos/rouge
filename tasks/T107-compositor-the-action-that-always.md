---
id: T107
title: Compositor: the action that always returns to the desktop (D84)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-23T19:35Z
---

## Goal

D84 (owner, 2026-12-17): "I want a consistent way that users can use to always go back to the desktop. An app should never be allowed to fully steal full screen and be unresponsive.

In the same way that on the iPad the home gesture ALWAYS works, I want to guarantee to users that they can NEVER get stuck in an app."

The compositor handles one reserved action before any app sees input:
- no app can bind, receive or inhibit it;
- it releases full screen, a hidden or locked pointer and a keyboard grab;
- it works when the app in front is frozen, and while an app reads input devices itself (D173).

What exists: an interim way out for developers. A press with Control and Command held takes the window under the pointer out of full screen, and no app sees that press (T263). It is removed when the reserved action comes.

What it waits for: which action it is, on a keyboard, a touchpad and a touch screen (Q99). The OS coordinator puts that to the owner (T114).

## Done when

- [ ] Q99 is answered by the owner, through the OS coordinator (T114): the action on a keyboard, a touchpad and a touch screen, and what it shows.
- [ ] In the compositor: the action works over a full-screen app with the pointer locked and hidden and the keyboard grabbed, and over an app that has stopped responding; a check holds each case.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:26Z The owner, 2026-12-17, of the guiding principles: "Actually yeah, all of these are meant more for the OS coordinator."
  - The principle, its open question and the design put to the owner go to the OS coordinator (T114).
  - This task is narrowed to what is built in the compositor, the shell and the app framework, following that design; its first Done-when item (the design or proposal put to the owner) moves to T114.
- 2026-12-18T02:43Z From the OS coordinator (D173, the owner's answers on how the guarantees are kept, 2026-12-18): an app may open a device directly when it asked for that permission and the user allowed it.
  - For this task: the way back to the desktop must hold while an app reads input devices itself (T107), and the indicator's list comes from a base-system monitor that also watches the devices, not only from PipeWire;
  - screen recording and location get the same indicator (T110).
- 2026-12-23T19:35Z reworded the goal; it was:
  - D84 (owner, 2026-12-17): "I want a consistent way that users can use to always go back to the desktop. An app should never be allowed to fully steal full screen and be unresponsive.
  - In the same way that on the iPad the home gesture ALWAYS works, I want to guarantee to users that they can NEVER get stuck in an app."
  - The compositor handles one reserved action before any app sees input;
  - no app can bind, receive or inhibit it;
  - it releases full screen, a hidden or locked pointer and a keyboard grab;
  - it works when the app in front is frozen.
  - First a proposal for what the action is (Q99), from what other systems reserve and what games, remote desktops and virtual machines need.
  - For when the shell's compositor is built (D66); the proposal can come earlier.
- 2026-12-23T19:35Z reworded item 1 of 'Done when'; it was: A proposal for the action on a keyboard, a touchpad and a touch screen, and what it shows, put to the owner (Q99).
