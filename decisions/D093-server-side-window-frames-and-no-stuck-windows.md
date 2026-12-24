---
id: D93
title: The compositor draws window frames for apps that accept it, and a window whose app draws its own can never leave the user stuck
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D202]
specs:
  - specs/13-app-framework.md
  - specs/02-desktop-environment.md
---

# D93: The compositor draws window frames for apps that accept it, and a window whose app draws its own can never leave the user stuck

Our compositor supports server-side decorations: for every app that accepts it, the compositor draws the window's title bar, buttons, borders and shadow. For apps that do not, and so draw their own frame, there is a way to handle the window that does not depend on the app, so that the user cannot get stuck with it.

**Status:** decided on 2026-12-18 by the owner. What the way for self-drawn windows is has not been designed (Q211).

## Context

On Wayland an app draws its own window frame unless it and the compositor agree otherwise through the decoration protocol (`xdg-decoration`): the app may ask, the compositor answers with who draws, and in server-side mode the app draws only its content. The protocol is all or nothing (an app cannot put its own toolbar into a frame the compositor draws) and it cannot be forced on an app that never asks: most GTK apps with a header bar keep their own frame, while Qt, Chromium-based apps, many games and X11 apps accept the compositor's. Our own apps, with a toolbar unified with the title bar, also draw their own.

A window whose app draws its frame can only be moved because the app asks the compositor to start the move when its title bar is pressed. An app that has stopped answering never asks, so its title bar and its close button are dead. That runs against the guarantees that the desktop always takes priority and that a user can never get stuck in an app (D86, D84).

The coordinator set this out when the owner asked about the protocol; the owner then decided.

## Options considered

- **Client-side frames only,** as GNOME's compositor does. Every app looks the way its toolkit draws it, and a frozen app's window is stuck.
- **Offer server-side frames and leave self-drawn windows as they are.**
- **Offer server-side frames, and give self-drawn windows a way that does not depend on the app** (chosen).

## Why this option

The owner, 2026-12-18: "Decision: yes, support server side decorators. And we will need an option for apps that don't support it so that they can't get stuck."

## Costs and consequences accepted

- The compositor has a frame of its own to draw, in our look, for third-party apps (the desktop spec already assumed it for Qt).
- Apps that keep their own frame will not match ours; for those we control only their theme and the side their buttons sit on.
- The compositor needs a second path to move, resize, minimize and close a window, which works when the app does not answer, and has to tell when an app has stopped answering.

## Open

Q211: what that path is; how our own framework's windows tell the compositor where their draggable region is, so that it moves them itself in the same frame as the pointer; and who draws the shadow and the corners of a window whose app draws its own frame.

## Links

- [specs/13-app-framework.md](../specs/13-app-framework.md): where the desktop's decisions made so far are held.
- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md): the compositor, and theming of GTK and Qt apps.
- [D84](D084-the-way-back-to-the-desktop-always-works.md), [D86](D086-the-desktop-always-takes-priority.md): the guarantees it serves.
- Task T120.
