---
id: D118
title: X11 apps are allowed through an optional XWayland in a separate process
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/02-desktop-environment.md
  - specs/03-app-model.md
---

# D118: X11 apps are allowed through an optional XWayland in a separate process

Apps that use X11 can run on Rouge, through XWayland. XWayland is optional and runs as a separate process, outside the compositor.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's recommendation. It closed open question Q11.

## Context

Terms:

- **Wayland** is the display protocol Rouge's desktop uses: apps talk to the **compositor**, the program that draws the screen.
- **X11** is the older Linux display protocol. Many apps still use it.
- **XWayland** is an X11 server that runs X11 apps inside a Wayland session.

Q11 asked whether "100% Wayland" means no X11 apps at all, or whether XWayland is allowed for older apps. 42% of Flathub apps request the X11 socket ([03-app-model.md](../specs/03-app-model.md) section 7). The desktop spec proposed the cheapest path: xwayland-satellite, a separate program that the niri compositor uses, so that no X11 code goes into our compositor ([02-desktop-environment.md](../specs/02-desktop-environment.md)).

The question put to the owner was: "X11 apps (Q11). Allow them through an optional, separate XWayland? Recommended: yes."

## Options considered

1. **No X11 apps.** Simplest, and excludes a large share of the catalog.
2. **XWayland built into the compositor**, as many desktops do. Puts X11 code in the compositor.
3. **An optional XWayland in a separate process.** Recommended.

## Why

The owner: "Yes." No reason was recorded beyond accepting the recommendation.

The orchestrator's reasons, from the specs: a large share of apps need X11; a separate process keeps X11 code out of the compositor and lets it be removed later.

## Costs and accepted consequences

- One more component to ship and maintain. The desktop spec puts xwayland-satellite's bus factor at two people. It is MPL-2.0; it runs as its own program, so that licence does not reach our code.
- What "optional" means for the user (a setting, or started only when an X11 app opens) is not designed.
- Flatpak Next, a planned redesign of Flatpak, includes an isolated XWayland per X11 app, which the app-model spec notes would help later ([03-app-model.md](../specs/03-app-model.md) sections 3 and 7).
- Nothing is built or tested.

## Supersedes and superseded by

Supersedes nothing. It closed open question Q11.

## Where the detail lives

- [02-desktop-environment.md](../specs/02-desktop-environment.md): XWayland in the compositor survey and the dependency risks.
- [03-app-model.md](../specs/03-app-model.md) section 7: X11 use on Flathub.
