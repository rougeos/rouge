---
id: T118
title: The starting set of apps (D92): the list, for the apps coordinator
status: queued
owner: apps coordinator
area: apps
created: 2026-12-18
updated: 2026-12-18T22:46Z
---

## Goal

For when the owner starts the apps coordinator, once the UI framework is more fleshed out; nothing to start now.

The owner's list of 2026-12-17 is recorded in D92 and specs/17-first-party-apps.md:
- Files (with Quick Look and Preview),
- Settings (with an accounts section that populates several apps),
- a web browser on the Chromium web view with an Arc-style or a Chrome-style layout,
- Mail and Calendar,
- Messages,
- Photos,
- Notes,
- a video player for local files,
- a simple passwords manager with access for agents;
- music undecided.

Mail/Calendar, Messages, Photos and Notes use adapters (providers, backends, sync) and, ideally, one shared architecture; some apps are also released for other platforms.

The apps coordinator starts from that spec: an order of building, what the framework still lacks for each, and the shared architecture (Q209) before the second such app is begun.

Existing tasks: T117 (Files requirements), T102 (Quick Look), T103 (Preview).

## Done when

- [ ] An order of building and a task per app, agreed with the owner.
- [ ] The shared architecture for apps with libraries and adapters proposed to the owner (Q209).

## Log

- 2026-12-18T02:23Z The owner added an app to the list (2026-12-18): "Other app to add to the list: app store."
  - Recorded as a refinement of D92 and a row in spec 17; the catalog behind it is decided elsewhere (Flatpak, D21; all of Flathub, D124).
- 2026-12-18T22:46Z Held, not worked on: the owner, 2026-12-18, "Actual apps will also be a different coordinator."
  - This task waits for the apps coordinator; the kit coordinator only keeps the watch on the area until then.
