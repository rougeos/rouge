---
id: D89
title: "The desktop will have a built-in agent mode: the desktop steps back and the agent works a window on a canvas of its own"
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/00-vision.md
---

# D89: The desktop will have a built-in agent mode: the desktop steps back and the agent works a window on a canvas of its own

The future desktop has a built-in mode in which the whole desktop moves away, in the manner of the Time Machine interface, and an agent takes the screen: it brings up a specific window and uses it on a blank canvas separate from the user's own interface, and can overlay information where it is needed. It runs on our own agent harness and app.

**Status:** decided on 2026-12-17 by the owner as an idea for the future desktop, to be done once everything else works. Nothing of its design is decided (Q204).

## Context

The owner listed it among new ideas for the future desktop. Agents are a first-class part of this operating system (the agent manager, `specs/05-agent-runtime.md`); this is the form their work on a graphical app would take in front of the user. The owner called it "SkyDive mode" after an existing product that lets an assistant operate a desktop in real time, and named an open project as a possible inspiration.

## Options considered

None were weighed: it was given as an idea, with its outline.

## Why this option

The owner, 2026-12-17: "built-in SkyDive mode. Maybe inspired by OpenSkydive, and using our agents harness/app under the hood. Idea is the whole desktop moves down, like the TimeMachine UI, and the agent can be fullscreen to bring up a specific window and use it on a sort of blank canvas separate from the user's UI, and also overlay info where needed."

## Costs and consequences accepted

Not weighed yet. What the outline already implies, as the coordinator reads it:

- The compositor is ours, so it can do this itself: a second scene beside the user's desktop, a window shown or worked there, and overlays above it. A desktop built on someone else's compositor could not.
- The guarantees hold in this mode as anywhere else: the way back to the desktop always works (D84), and an agent at work is never unseen (D85).

## Refinement, 2026-12-17: the user chooses how the agent answers

The owner, the same day: "i think we should let the user decide whether the agent can also reply with voice, in addition to taking actions on screen. Or just provide feedback through the overlay."

So in this mode the agent always acts on screen, and how it speaks back is the user's setting: by voice as well, or only through the overlay. It is the owner's leaning ("i think"), recorded as the direction for the design (Q204), which also has to say where the choice is made and what the default is.

## Open

Q204: the whole design. Also open: which open project the owner meant by "OpenSkydive"; the coordinator did not identify it with certainty and it is to be confirmed before it is studied.

## Links

- [specs/00-vision.md](../specs/00-vision.md): the vision, where it is listed.
- [D84](D084-the-way-back-to-the-desktop-always-works.md), [D85](D085-no-app-runs-in-the-background-unseen.md).
- Task T116.
