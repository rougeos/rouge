---
id: T112
title: Seamless app updates: apps that restore their exact state are updated in the background behind a picture of their window (D170)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T00:23Z
---

## Goal

For the long-term vision, not for now.

The owner, 2026-12-18: "apps should be able to mark if they support restoring their exact state on restart.

If an app is marked as such, the OS can decide to update it in the background when not touched for a while by showing a screenshot of the window in its place, updating the app, and restarting it in the same position.

Such apps will be also able to signal to the OS whether they have something happening that shouldn't be stopped. This will allow, for supported apps, a very seamless updating experience." (D170).

Three parts:
- how an app declares that it restores its exact state and how the framework makes that easy to get right;
- the 'do not stop me now' signal;
- and the swap itself, done by the compositor (a still picture of each window in its place, the app stopped, updated, started again in the same position, the picture replaced by the live window).

The update of the app's files is the OS side (Flatpak, per user; task T091 and what follows it). Open points are Q165.

Created by the OS coordinator from the owner's message; the kit coordinator owns it, with the OS coordinator for the update part.

## Done when

- [ ] A design put to the owner: the declaration, the busy signal, what 'not touched for a while' means, what the user sees if they come back mid-update, and what happens when a restored app is not in the state it promised
- [ ] A first-party app is updated this way with a window open, and comes back in the same place and state; shown in a test

## Log

- 2026-12-18T00:23Z assigned: kit coordinator
- 2026-12-18T00:23Z Taken by the kit coordinator, queued: for the long-term vision, not for now (D170).
  - It leans on D85 (an app updated in the background is still shown) and on the framework's state restoration, which does not exist yet.
