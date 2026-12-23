---
id: T851
title: Store — Show one Install action and distinguish staged updates
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T14:18Z
parent: T508
---

## Goal

Apply D410 to the T508 catalog design. Keep a single clear Install action on the app’s own page. The system checks the signed Store. A first launch still asks for permissions. Store removal always keeps data.

Show when an update is installed while the earlier version is still running. Keep the current preview available during the design round. Use generated data until the OS service and Kit support the actions.

## Done when

- [ ] Review the app page, pending and refused installs, removal with data retained and an update ready on the next start. No Install button in a search result.
- [ ] Check one activation per request, reconcile a lost reply and confirm the installed behavior from main with T807 and Kit.

## Log

- 2026-12-23T14:15Z started: Applying D410 to the Store design. Keeping the current preview available while preparing the full catalog in scratch.
- 2026-12-23T14:18Z OS proposal for T516 stage B uses a job that outlives the window. A Watch result replaces the whole jobs list. Use the service’s restart flag for the next-start message, allowing several active versions. Store removal always keeps data.
