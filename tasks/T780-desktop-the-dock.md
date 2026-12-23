---
id: T780
title: Desktop: the dock
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T11:58Z
---

## Goal

The dock at the bottom of the screen, as a real piece of the desktop's shell: the running apps, the apps a person keeps there, and the way back to a minimized window.

D80 decided that the desktop has one, and several decisions wait for it. It had no task of its own until now.

What already leans on it:
- Minimize does nothing until the dock exists (D202).
- An app that is starting, or does not respond, is shown there (T662, D230).
- The launcher opens from it and sits above it (D99).
- A folder can be pinned in it, Downloads first (T774).
- Any window can be moved from it (D202).

The canvas has a prototype of it, whose sizes, colors and behavior were its agent's choices and not the owner's.

## Done when

- [ ] A design round with the owner from the prototype: size, material, what a press and a second press do, the mark of a running app, whether it hides, where a minimized window goes
- [ ] Built as a piece of the shell on our own compositor, with the space it reserves declared, seen in the image
- [ ] A window can be minimized to it and brought back; the frame's minimize button is live
- [ ] Which app has which windows comes from the compositor's list, given to the shell only
