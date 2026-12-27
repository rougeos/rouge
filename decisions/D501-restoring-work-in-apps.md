---
id: D501
title: Restore apps, windows and unfinished work on restart
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D219, D242]
refines: [D41, D170]
specs:
  - specs/00-vision.md
  - specs/10-reactive-data.md
  - specs/17-first-party-apps.md
---

# Restore apps, windows and unfinished work on restart

The desktop should restore the user's apps and windows after a restart. Each app should drive as much of its working state as possible from its database, deriving the current screen from saved facts so that reopening restores the user's work, layout and place.

**Status.** Decided on 2026-12-21 by the owner (T412, T425, T426). The desktop's placement and upgrade protocols remain open.

## Context

[D41](D041-react-like-ui-framework.md) established live SQLite queries as the basis of our apps. [D170](D170-seamless-app-updates.md) envisages replacing a running app while its windows appear to stay in place. Returning to an inbox after an update is a disruption if the user was halfway through writing a reply in a second window.

## Options considered

A screen can hold its state until it unmounts. It can also reconstruct itself by reading durable facts. For onboarding, saving the current step alongside the answers would create two records of progress that could disagree. The owner chose to derive it from the answers.

## Why

The owner wants the user to be able to resume almost exactly where they left off, including when the app was updated in the meantime.

> There's a limit of course (we don't want a dropdown open/closed state to be in DB), but the idea is that we can update apps seamlessly and the user barely realizes because they never lose anything.

> The concept applies to things like an onboarding flow for example: instead of storing steps in temporary state, just derive the current state from what was already written in DB. This way a restarted onboarding resumes exactly where it was.

The owner extended this goal to restarting the machine.

> The compositor should also be able to restore apps and their windows on restart, like macOS does. Let's add it as a goal and notify the kit coordinator.

## Consequences

A message draft is work even before Send. A chosen divider position or a window on a second screen carries context. These need to survive a restart. A dropdown being open belongs to the current interaction. Saving the work requires a write policy and migrations that preserve unfinished work as well as completed records.

The app and desktop must cooperate to restore windows. [D172](D172-window-layout-principles.md) requires per-monitor layouts and reachable windows. A proposal in [spec 10](../specs/10-reactive-data.md) splits the work between relaunch by the signed-in session, content restored by apps and placement by the compositor.

The goal leaves the mechanics and the user's choice to reopen or start clean open. A machine restart, signing out and back in, a single app update and a compositor crash need separate policies. The criteria for declaring an app safe to update remain open.

## Relationship to earlier decisions

This refines D41 and D170. It leaves [D70](D070-consistency-before-responsiveness.md) in force. The first render after a local commit must already reflect its changes.

See [reactive app data](../specs/10-reactive-data.md), [first-party apps](../specs/17-first-party-apps.md) and the [vision](../specs/00-vision.md). Q165 and Q167 in the [tracker](../specs/open-questions.md) cover the remaining desktop work.
