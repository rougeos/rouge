---
id: T851
title: Store — Show one Install action and distinguish staged updates
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T14:45Z
blocked: Awaiting the Store design round on T508 and the installation service in T807. The sample exercises no live install.
parent: T508
---

## Goal

Apply D410 to the T508 catalog design. Keep a single clear Install action on the app’s own page. The system checks the signed Store. A first launch still asks for permissions. Store removal always keeps data.

Show when an update is installed while the earlier version is still running. Keep the current preview available during the design round. Use generated data until the OS service and Kit support the actions.

## Done when

- [x] Review the app page, pending and refused installs, removal with data retained and an update ready on the next start. No Install button in a search result.
- [ ] Check one activation per request, reconcile a lost reply and confirm the installed behavior from main with T807 and Kit.

## Log

- 2026-12-23T14:15Z started: Applying D410 to the Store design. Keeping the current preview available while preparing the full catalog in scratch.
- 2026-12-23T14:18Z OS proposal for T516 stage B uses a job that outlives the window. A Watch result replaces the whole jobs list. Use the service’s restart flag for the next-start message, allowing several active versions. Store removal always keeps data.
- 2026-12-23T14:27Z The simulated queue survives page navigation in this window. Press Install on the product page to wait, download, install or cancel. Library and Updates show available updates and an installed version waiting for the next launch. A refused install, removal with retained data and the featured product drew in light and dark. No live jobs or service.
- 2026-12-23T14:34Z The design is in 9f16f65c1 on kit/t508-app. Install appears on product pages only. Waiting, download, cancellation, refusal, retained data and next-launch update states are simulated in the sample window.
  - No installation, permission grant or persistent change takes place. Lost replies, service lifetime, activation checks and real behavior remain for integration after review.
- 2026-12-23T14:45Z checked: Review the app page, pending and refused installs, removal with data retained and an update ready on the next start. No Install button in a search result.
- 2026-12-23T14:45Z blocked: Awaiting the Store design round on T508 and the installation service in T807. The sample exercises no live install.
