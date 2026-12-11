---
id: D3
title: The desktop draws on Olo, with a modern style, and not on COSMIC
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
---

# D3: The desktop draws on Olo, with a modern style, and not on COSMIC

The desktop takes inspiration from the [Olo desktop](https://olo-desktop.com/), with a modern style: animations and shadows. It is not modeled on COSMIC's look.

**Status:** decided on 2026-12-10 by the owner. How the desktop is built (compositor library and UI toolkit) is a separate, open question (Q4).

## Context

The founding brief asks for a new desktop environment written in Rust, running only on Wayland (the modern Linux display protocol). Two existing Rust desktops were the obvious references:

- **COSMIC**, System76's desktop, with its compositor cosmic-comp.
- **Olo**, a newer desktop by a single author, whose design is the closest existing thing to this project, including how agents drive its UI ([02-desktop-environment.md](../specs/02-desktop-environment.md) section 2.5).

## Options considered

- Model the look on COSMIC.
- Take inspiration from Olo, restyled.
- Neither, starting from a blank page.

## Why

A preference of the owner, stated as: "I want to take some inspiration from" Olo, "but with a modern style (animations/shadows). I haven't been convinced by what I've seen of Cosmic so far in terms of look nor reliability."

## Costs and accepted consequences

- The look is ours to design. Olo's own style is drawn with bevels and whole-pixel frames; a modern look means redrawing widgets and adding soft shadows, rounded corners and animation to the compositor ([02-desktop-environment.md](../specs/02-desktop-environment.md) section 2.5).
- The desktop analysis recommends borrowing Olo's ideas and specific MIT-licensed code, not forking it, and not forking cosmic-comp either. That recommendation is part of Q4, not of this decision.
- How far the look may drift from GNOME's Adwaita, which third-party GTK apps follow, is open (Q19). Whether to contact Olo's author is open (Q26).

## Supersedes and superseded by

Nothing.

## Where the detail lives

- [02-desktop-environment.md](../specs/02-desktop-environment.md): sections 2.3 (reliability of existing compositors, COSMIC included), 2.4 (effects) and 2.5 (Olo, examined).
