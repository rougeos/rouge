---
id: D454
title: Each person's apps share a network of their own
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D584, D587]
refines: [D184]
specs:
  - specs/03-app-model.md
  - specs/04-state-model.md
---

# D454: Each person's apps share a network of their own

The apps of a signed-in person that may use the internet share a small network of their own. A helper program carries their traffic to the real network and back. They reach each other on `localhost`; they do not reach another person's programs or the system's services.

- Finding devices at home comes back through a relay of ours, before any app is offered to people.
- Another device reaches a server inside an app only after the person has allowed it for that app.

**Status:** decided on 2026-12-28 by the owner, answering task T2143 (the first of three options, "All three as recommended"). The network is built and on `main` since 2026-12-28; the relay for the home network (T2333) and the question (T2334) are not.

## Context

Linux gives all programs of a computer one network. Flatpak offers an app all of it or none. An app that may use the internet therefore also gets `localhost`, the address by which the programs of one computer talk to each other, whoever started them.

Rouge lets a second person sign in beside the first ([D252](D252-a-second-person-signs-in-beside-the-first.md)). Their programs then run at the same time, so this has to be split first.

## Options considered

1. **One network for everything**, as today. It keeps nobody apart.
2. **A network for every single app.** The strictest. An app that says "sign in with your browser" gets its answer over `localhost`, and password managers and local web development work that way too. All of it breaks until a bridge is written.
3. **One network, closed by rules.** The rules available to Flatpak know port numbers and not addresses, so they cannot say "not this computer".
4. **A network for each person's apps.** Chosen.

## Why

It closes what has to be closed between two people, and keeps what one person's apps do together. In a trial on real hardware, calls, games and downloads were no worse than without it.

The owner took the recommendation and asked one thing about servers inside apps: "could we detect when an app wants that based on whether it listens on 127.0.0.1 or 0.0.0.0?" That is taken up as the moment to ask the person:

- An app that listens on `127.0.0.1` means its own computer, and nobody is asked.
- An app that listens on every address may want other devices. The person is asked then, once for that app. It is not taken for a yes, since many programs listen everywhere without needing it.
- With UDP, which many games use, an app that waits for others looks like one that only sends. There the switch in Settings remains.

This is still to be tried.

## What it costs

- One helper process for each signed-in person, about 12 MB of memory. It is `pasta`, which is in the image already, for containers.
- One more patch of ours to Flatpak, and one rule that the system sets.
- **A relay to write.** The helper carries an app's question to the home network, but not the answer back. The relay covers casting, speakers and printers. Programs with a way of their own to find each other, LocalSend and some games among them, are added by name.

## Supersedes and superseded by

Refines [D184](D184-app-permissions-start-from-block-everything.md): what the permission to use the network gives an app.

## Where the detail lives

- [03-app-model.md](../specs/03-app-model.md)
- [04-state-model.md](../specs/04-state-model.md), several people at one computer
- VPN apps build on it: [D455](D455-a-vpn-carries-one-persons-whole-session.md)
