---
id: T2820
title: Apps — Separate finding and connecting to nearby devices from accepting connections
status: queued
owner: unassigned
area: os
created: 2026-12-30
updated: 2026-12-30T23:14Z
parent: T2143
---

## Goal

A video player might need to find a TV and connect to it. It need not accept connections from other devices. Settings needs to explain and independently control these choices if the system can enforce them.

The owner in T498, 2026-12-30

“But just so that I understand: is this only for the app listening on the local network? Do we have a different permission for the app accessing devices on the local network? (Like macOS has). Sounds like we should account for both no?”

D454 and T2334 cover incoming connections. Check what apps with internet access can discover through T2333 and what they can contact directly. This part of Q17 is open.

## Done when

- [ ] Describe current behavior for a printer, a TV and a game hosted on this computer. Include the effect of denying incoming connections.
- [ ] Propose how to let someone deny local discovery and contact per app while keeping internet access. Explain limits and costs to the owner before deciding. Tell Kit and Apps what Settings can show.
