---
id: D80
title: The desktop starts with a Mac layout, a global menu bar at the top of the screen and a dock at the bottom, with window controls at the top start
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D270]
specs:
  - specs/13-app-framework.md
  - kit/design/README.md
---

# D80: The desktop starts with a Mac layout, a global menu bar at the top of the screen and a dock at the bottom, with window controls at the top start

The desktop shell shows the focused app's menus in one bar at the top of the screen, the running apps in a dock at the bottom, and each window's close, minimize and zoom controls at the top start of the window, as on a Mac. Windows do not carry their own menu row, and there is no taskbar. This is the layout the desktop starts with; a choice of layouts may be offered later.

**Status:** decided on 2026-12-17 by the owner.

## Context

The desktop shell had no layout yet. The owner had asked for prototypes in the canvas before anything is built for real: "a basic desktop shell, a finder/explore type app, a messaging app". The shell prototype was built in two layouts so that the choice could be made by looking at both with the same two apps open (canvas entries under Prototypes/Desktop, task T017):

- **A:** the focused app's menus in a bar at the top of the screen, with status items and the clock at its end; a dock at the bottom with the running apps; window controls at the top start.
- **B:** each window carries its own menus in a row under its title bar; a taskbar at the bottom holds the apps, the status items and the clock; window controls at the top end, as on Windows and many Linux desktops.

Both layouts draw the same menus from one definition, so the choice is about where they appear, not what they contain.

## Options considered

- **A, a global menu bar and a dock** (chosen).
- **B, menus in each window and a taskbar.**
- **Neither yet**, with comments first. Offered to the owner; not taken.

## Why this option

The owner chose A after seeing both in the canvas (task T079), and added: "we'll start with a mac layout. We might offer a choice of different layout at a later point". No further reason was given. The orchestrator's note, not the owner's words: it is the layout of the classic macOS interface guidelines the project already follows for behavior (D63), and the window frame built earlier already puts its controls at the top start.

## Costs and consequences accepted

- An app's menus are not inside its window: the shell needs a way for each app to publish its menus to the bar (a protocol between apps and the shell, and its place in the framework), and apps written for other Linux desktops, which draw their own menus in the window, will keep theirs there unless they are adapted.
- The top of the screen is taken by the bar on every display; a full-screen window has to say what happens to it.
- The prototype's details (the bar's and the dock's sizes, colors and materials, the dock's behavior) were chosen by the agent that built it and are not decided by this record; they stay open to the owner's comments.
- Layout B is kept as a canvas entry. It is not developed for now, but it is not ruled out: the owner may later offer a choice of layouts, so nothing in the shell or the framework should make a second layout impossible (the prototype already draws both from one definition of the menus).

## Links

- [specs/13-app-framework.md](../specs/13-app-framework.md): the canvas, its prototypes and the framework the shell is built with.
- [kit/design/README.md](../kit/design/README.md): the design notes.
- [D63](D063-the-classic-macos-guidelines-are-the-ux-reference.md), behavior follows the classic macOS interface guidelines; [D66](D066-the-shell-is-rust-eventually-prototyped-in-typescript.md), the shell is written in Rust eventually and prototyped in TypeScript.
