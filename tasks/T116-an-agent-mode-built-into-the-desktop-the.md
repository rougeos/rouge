---
id: T116
title: An agent mode built into the desktop: the desktop steps back and the agent works a window on its own canvas (D89)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-23T11:01Z
---

## Goal

For the future desktop, once everything works; not for now.

The owner, 2026-12-17: "built-in SkyDive mode. Maybe inspired by OpenSkydive, and using our agents harness/app under the hood.

Idea is the whole desktop moves down, like the TimeMachine UI, and the agent can be fullscreen to bring up a specific window and use it on a sort of blank canvas separate from the user's UI, and also overlay info where needed."

First a design put to the owner (Q204):
- how the mode is entered and left (D84 holds: the way back always works),
- what the transition is,
- how the agent brings a window onto its canvas without taking it from the user's desktop state,
- what it may overlay,
- what the user can do meanwhile,
- and what it needs from the compositor (a second scene, windows shown in two places or moved, overlays above a window) and from the agent manager.

The references the owner named are to be studied first; the coordinator has not identified with certainty the open project meant by "OpenSkydive".

## Done when

- [ ] The references studied and a design put to the owner (Q204), agreed with the OS coordinator where it touches the agent manager.
- [ ] In the shell: the mode entered and left, a window worked by an agent on its canvas with an overlay, shown in a test.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T01:09Z The owner, 2026-12-17: "i think we should let the user decide whether the agent can also reply with voice, in addition to taking actions on screen. Or just provide feedback through the overlay."
  - Added to D89 as a refinement and to Q204: the design says where the user chooses and what the default is.
- 2026-12-23T11:01Z The owner, 2026-12-23 (T607): "We will have quick modes to go into agent mode and even skydive mode". The quick ways in have a task of their own, beside this design.
