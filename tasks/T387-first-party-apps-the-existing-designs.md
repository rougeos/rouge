---
id: T387
title: First-party apps, the existing designs and the first working version of each
status: done
owner: app design inventory agent
area: apps
created: 2026-12-22
updated: 2026-12-22T03:27Z
parent: T118
---

## Goal

Compare the app list and decisions with existing prototypes, designs and tasks. Identify a small piece of real functionality per app and what remains open.

## Done when

- [x] Check the existing designs against the first-party list, including the platform commitments.
- [x] Report the candidate first working versions, missing decisions and dependencies to the apps coordinator.

## Log

- 2026-12-22T03:22Z started
- 2026-12-22T03:22Z D92 includes the store. The browser targets Rouge, macOS and Windows. Mail and Calendar also go beyond Rouge, with the platforms still to confirm.
- 2026-12-22T03:22Z T304 opens the two prototype windows over fixtures. Files has history and commands, Messages has live conversations with timed replies. T372 holds the Settings mockups on a Kit branch.
- 2026-12-22T03:22Z checked: Check the existing designs against the first-party list, including the platform commitments.
- 2026-12-22T03:22Z Tasks watches a real folder and reconciles missed events. The Notes template opens an in-memory database, and the canvas inbox is generated data. The web demo documents Apple Silicon macOS only.
- 2026-12-22T03:23Z Sent the apps coordinator first versions and dependencies for every D92 app and the related handoff tasks. Proposed read-only Home browsing first and durable local notes next. Order awaits T118, shared architecture Q209.
- 2026-12-22T03:23Z checked: Report the candidate first working versions, missing decisions and dependencies to the apps coordinator.
- 2026-12-22T03:23Z Reviewed the designs, the in-memory template and the Tasks folder watcher. Carrying the proposed first versions and their dependencies into the apps plan.
- 2026-12-22T03:27Z done

## Result

The starting points for all the agreed apps are in specs/apps-plan.md, on main in 528313cf.

The coordinator checked the Files and Messages fixtures, the Tasks folder watcher and the in-memory template. Files first and Notes next is a proposal in T118. No app was built or run for this inventory.
