---
id: D241
title: An app may keep the screen on while its window can be seen, and the menu bar shows which one does
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D184, D240]
specs:
  - specs/13-app-framework.md
---

# D241: An app may keep the screen on while its window can be seen, and the menu bar shows which one does

Every app, ours or not, may ask that the screen does not dim, lock or sleep. The request counts only while the app's window can be seen. The menu bar shows which app does it, with a way to stop it.

**Status:** decided on 2026-12-23 by the owner, on task T764. The compositor's part is built: it counts a request only while the window is seen, tells the desktop which app makes it, and lets the person stop that app. Where the person sees it was settled on 2026-12-26 (the refinement below); that part is being built.

## Context

A video, a call or a slide show asks the system not to dim, lock or sleep while it runs. Permissions start from "block everything" (D184), and D240 left this one open. Until it was answered, only the programs of the session itself could ask.

## What was considered

1. **Yes, while the app's window can be seen, shown in the menu bar with a way to stop it.** Chosen.
2. Only after the person has said yes, once for each app.
3. Only Rouge's own apps. A video in another browser would then dim.

## Why

The coordinator recommended the first option and the owner chose it: "Yes, while the app's window can be seen. The menu bar shows which app does it, with a way to stop it."

It fits two rules the owner had already given: an app never does something unseen that the person would want to know (D87, for the camera and the microphone), and the person can always end what an app does.

## What it costs

- An app can keep a laptop's screen on, and use its battery, for as long as its window is in view. The person sees it and can stop it, and nothing asks them first.
- The menu bar gets one more sign to show.

## What always wins

A closed lid, or choosing Sleep, puts the machine to sleep whatever an app asked.

The answer holds for every way an app has to ask: the compositor's own request, and the desktop portal's for a sandboxed app.

## Refinement, 2026-12-26: the Control Center shows it, not the menu bar

The design round (T868) first drew a sign in the menu bar, there while an app keeps the screen on. The owner: "I'm not sure I'm a fan of this being always visible. Can we explore this as a tile in control center instead?"

Two ways were drawn: the Control Center's Keep Awake tile names the app, or a tile of its own that is there only while an app asks. The owner chose the first: "Yeah let's go with 1."

- The Keep Awake tile names the app that keeps the screen on, or says "2 apps". Nothing shows in the menu bar.
- A press on the tile lets the screen turn off again, and the next press allows the apps again. With several apps, a menu under the tile lists them, each with its own check mark.

What it costs: the bar no longer tells the person by itself. They see which app it is when they open the Control Center.

The rest of the decision stands: every app may ask, the request counts only while the window can be seen, and the person can stop it.
