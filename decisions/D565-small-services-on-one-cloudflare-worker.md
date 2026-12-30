---
id: D565
title: Our small services run on one Cloudflare Worker for now
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D453, D467]
specs:
  - specs/42-networks.md
---

# D565: Our small services run on one Cloudflare Worker for now

The service that answers "am I online?" and the one that works out roughly where a computer is run on a single Cloudflare Worker for now. We rent no computers for them.

**Status:** decided on 2026-12-29 by the owner, answering task T2329. Not deployed yet. The name is a subdomain of the project's domain, for now.

## Context

Two small services of ours need a place on the internet. One answers a computer that joins a network and asks whether it is online ([D453](D453-a-small-server-says-whether-a-computer-is-online.md)). The other answers a computer whose person allowed an app to know the place ([D467](D467-finding-where-the-computer-is.md)).

A Worker is a small program that Cloudflare runs on its own machines, in many places. Our website is built for the same kind of place.

## Options considered

1. **Two rented computers at two companies, for both services,** under a plain name. About 5 to 8 euros a month each. Recommended by the coordinator.
2. The same, under a name with the project's name in it.
3. Four computers, two for each service.
4. Later.

A ready service for web pages had been looked at on the page before the question, and not recommended: it uses its own certificate, and shares its address with others.

## The owner's answer

> We're doing none of this, we're going to use a single cloudflare worker for now.

On the name, the same day:

> We'll probably use a rougeos subdomain for now.

## Why

The owner gave no reasons. What follows from the choice: there is no computer of ours to keep up to date, and no second company to pay.

## What it costs

- **Cloudflare sees what we see.** The address of the person's network and the time, for both services; for the place also the numbers of the Wi-Fi boxes around them, while a request is answered. We keep nothing of a single request, but what Cloudflare keeps is its own to say. The words at the first start have to be true of this too.
- **"No internet" rests on one server.** [D453](D453-a-small-server-says-whether-a-computer-is-online.md) had asked for two, since a single rented computer that failed would make every computer say it wrongly. A Worker runs in all of Cloudflare's places, so one is enough. It is wrong while Cloudflare as a whole is away, and on a network that blocks Cloudflare.
- **The asking program changes.** It was written for servers at fixed addresses, with certificates from a root of our own. A Worker has a name, shares its addresses with others and has a public certificate. So the program looks the name up, and trusts the few authorities that Cloudflare uses, listed in our file. The system can no longer hold it to two addresses: a fault in it could reach the internet and the local network, though not this computer's own services.
- "For now": a later move must not need a new version of the system. So the name has to be one that we own. A name with the project's in it tells the network that a computer is on which system it runs; accepted for now.

## Still open

- Whether Google's service is a source for the place ([D467](D467-finding-where-the-computer-is.md)).

## Supersedes and superseded by

Refines [D453](D453-a-small-server-says-whether-a-computer-is-online.md) and [D467](D467-finding-where-the-computer-is.md), which left the place open.

## Where the detail lives

- [The networks](../specs/42-networks.md), section 1
- [The program that asks](../os/services/online/README.md)
- Tasks T2329 and T2056
