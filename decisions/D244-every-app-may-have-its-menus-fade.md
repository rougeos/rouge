---
id: D244
title: Every app may have its menus fade as they close, drawn by the desktop
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D184, D229, D240]
specs:
  - specs/13-app-framework.md
  - desktop/compositor/README.md
---

# D244: Every app may have its menus fade as they close, drawn by the desktop

Any app, one in a sandbox included, may ask the desktop to show the last picture of its own menu for a moment after the menu has closed, so that the menu leaves with the standard exit.

**Status:** decided on 2026-12-26 by the owner, on task T769. Our own programs have had it since 2026-12-24. Opening it to sandboxed apps is written, and reaches `main` once two outside readers have read the code with that in mind.

## Context

A menu closes with the standard exit (D229, T760). A menu that reaches past the edge of its window has a surface of its own, and that surface holds the keyboard and the next press until the app lets go of it. An app that kept it for the time of a fade would lose the click after the menu.

So the app lets go at once, and the compositor draws the fade from the last picture of the menu.

Under D184 an app starts with no permission, and the owner rules on each one that every app gets. Until this decision only programs outside a sandbox could ask.

## What was considered

1. **Every app may use it.** Chosen.
2. Only our own apps. Other apps' menus would go on closing at once.

## Decision and reasons

The owner chose the first. No reason was given beyond the choice.

This is what the coordinator put to the owner with the question:

- An app gets a picture of its own menu, where it was, fading for at most 0.2 s.
- The picture takes no click and no key, and the app cannot choose how long it lasts.
- All the pictures together never cover more than one screen.
- The app learns nothing.
- An app has to ask. One that does not know of it changes nothing.

## What it costs

- An app can make the compositor draw and hold a picture. The bound is 16 pictures, and together one screen's pixels, in any quarter of a second. A menu past that closes at once.
- It is a protocol of our own (`rouge_popup_exit_v1`), so only an app or a toolkit written for it asks. Apps built with our framework do.
