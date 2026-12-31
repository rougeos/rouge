---
id: T2820
title: Apps — Separate finding and connecting to nearby devices from accepting connections
status: in-progress
owner: unassigned
area: os
created: 2026-12-30
updated: 2026-12-30T23:53Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2143
---

## Goal

A video player might need to find a TV and connect to it. It need not accept connections from other devices. Settings needs to explain and independently control these choices if the system can enforce them.

The owner in T498, 2026-12-30

“But just so that I understand: is this only for the app listening on the local network? Do we have a different permission for the app accessing devices on the local network? (Like macOS has). Sounds like we should account for both no?”

D454 and T2334 cover incoming connections. Check what apps with internet access can discover through T2333 and what they can contact directly. This part of Q17 is open.

## Choice

Should apps ask before they find or connect to devices on your network, as on macOS?

You were right: today we only have the permission for connections that come in. Every app that uses the internet can also find your TV, printer, storage or router and connect to them, and no switch stops it.

What I propose: a second permission of its own, 'Find and connect to devices on your network'. An app is asked about once, when it first tries while its window is in front. With a no, the internet and your other apps on this computer still work.

What it costs: a small system service has to filter each app, read by both outside reviewers. Printing needs a system print dialog beside it, since apps talk to printers themselves today. It comes after the work for your M1.

What it can not do: an app that is allowed could pass things on for one that is not.

1. Yes, as proposed
2. Yes, but a switch in Settings only, no question
3. Not now

Lean: 1

## Done when

- [x] Describe current behavior for a printer, a TV and a game hosted on this computer. Include the effect of denying incoming connections.
- [x] Propose how to let someone deny local discovery and contact per app while keeping internet access. Explain limits and costs to the owner before deciding. Tell Kit and Apps what Settings can show.

## Log

- 2026-12-30T23:53Z started
- 2026-12-30T23:53Z Read the code and the other systems' rules.
  - Today there is one permission, for connections coming in. Any app with internet access can find TVs, speakers and printers and connect to devices on the local network, whether that switch is on or off.
  - The switch for incoming connections covers TCP only, so a game that hosts over UDP is not reached even with it on.
  - No system print dialog exists yet, so an app has to talk to the printer itself.
- 2026-12-30T23:53Z Proposed to the coordinator: a second permission for each app, asked once, enforced on the app's own control group, with the one shared network kept. Nothing built or changed; the choice is the owner's.
- 2026-12-30T23:53Z checked: Describe current behavior for a printer, a TV and a game hosted on this computer. Include the effect of denying incoming connections.
- 2026-12-30T23:53Z checked: Propose how to let someone deny local discovery and contact per app while keeping internet access. Explain limits and costs to the owner before deciding. Tell Kit and Apps what Settings can show.
- 2026-12-30T23:53Z asked: Should apps ask before they find or connect to devices on your network, as on macOS? You were right: today we only have the permission for connections that come in. Every app that uses the internet can also find your TV, printer, storage or router and connect to them, and no switch stops it. What I propose: a second permission of its own, 'Find and connect to devices on your network'. An app is asked about once, when it first tries while its window is in front. With a no, the internet and your other apps on this computer still work. What it costs: a small system service has to filter each app, read by both outside reviewers. Printing needs a system print dialog beside it, since apps talk to printers themselves today. It comes after the work for your M1. What it can not do: an app that is allowed could pass things on for one that is not. (1: Yes, as proposed; 2: Yes, but a switch in Settings only, no question; 3: Not now)
