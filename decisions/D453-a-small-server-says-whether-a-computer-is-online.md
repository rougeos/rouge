---
id: D453
title: A computer asks a small server of ours whether it is online, and the setup may ask too
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D565]
refines: [D113]
specs:
  - specs/04-state-model.md
---

# D453: A small server of ours says whether a computer is online

When a person joins a network, the computer may ask a small server of ours one question: "am I online?". The setup of a new computer may ask as well, before anybody has an account. The sign-in screen of a computer that is already set up asks nothing.

**Status:** decided on 2026-12-28 by the owner, answering task T751 (the first of three options, "Both as recommended"). The server comes when there is a place to run it. Until then a computer asks an address that belongs to nobody.

## Context

Hotel and airport networks often want a sign-in page first. The owner, on 2026-12-23: "Yes, like macOS." The page opens by itself in a small window.

The first stage is on `main` and asks no server. It sends a plain web request to 192.0.2.1, an address kept for documentation, which no computer has. If a page answers, the network caught the request and wants a sign-in. This has two limits:

- It can never say that the computer is online. A network whose own line is down looks like any other.
- It misses networks that send only names astray, not addresses.

[D113](D113-before-sign-in.md) allows only time sync and system updates before anyone signs in. It left open whether such a check is allowed (question Q117). During the setup nobody has an account yet, but a person is there and has just picked the network.

## Options considered

1. **A server of ours, and the setup may ask too.** Recommended.
2. Point by point.
3. **No server:** only what works without one.

Asking the server that Google, Apple, Mozilla or GNOME runs for its own was looked at and not recommended: they would learn where our computers are, and nobody has offered it to us.

## Why

- With the server the menu can say "No internet" when the network is there and its line is not, and more sign-in pages are found.
- Without the check, a computer that is set up in a hotel cannot get past the hotel's page.

The owner took the recommendation and gave no further reason.

## What it costs

- **What the server sees:** the public address of the network, the time, and that it is one of our computers. The request carries no version, no number of the computer and no cookie. Nothing about a single request is kept.
- **A switch in Settings** turns the check off for a person. Then nothing is asked.
- **A server to run.** It must answer whenever a computer joins a network. Where it runs and what it is called are not decided. While it does not answer, a computer says less, and nothing else changes.
- The check runs when a person joins a network, wakes the computer or opens the menu, and every few seconds while the sign-in window is open. Otherwise never by the clock.

## Supersedes and superseded by

Refines [D113](D113-before-sign-in.md): beside time sync and system updates, the setup of a new computer may have the network asked. Closes question Q117. Refined by [D565](D565-small-services-on-one-cloudflare-worker.md): the server is a Cloudflare Worker for now.

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md), section 7, case H7
- [The network service](../os/services/network/README.md)
