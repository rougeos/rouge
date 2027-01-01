---
id: D467
title: Finding where the computer is goes through a service of ours, offered at the first start
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D565, D576]
refines: []
specs:
  - specs/03-app-model.md
---

# D467: Finding where the computer is

The first start offers a choice about location services. The switch starts on under [D576](D576-first-setup-privacy.md). With them on, the computer asks a cloud service of ours, which works out roughly where it is. With them off, a person can type a place instead.

**Status:** decided on 2026-12-28 by the owner, in the answer to task T2056. Not built. Whether Google's service is one of the sources is left open.

## Context

A PC has no GPS. It can hear the Wi-Fi boxes around it, and each has a fixed number. Somebody who holds a map of those numbers can say where that is. So finding the place by itself always sends something out, and what is sent is enough to know a person's home.

Our browser needs an answer at its first release, for a page that asks "where are you?". An app gets the place only after the person allowed that app.

## Options considered

1. **A typed place, and a look-up that starts off.** The computer itself would ask beaconDB, a free and open service run by one volunteer. Recommended.
2. **Only a typed place.** Nothing is ever sent.
3. **The look-up is on from the start,** for an app that was allowed.
4. Point by point.

## The owner's answer

> I answer point by point; During onboarding we will offer to enable location services. If disabled, a location can manually be provided. If enabled, it goes through our cloud services that can rely on beacondb + geoIP and other signals to provide an approximate location (possibly google's services too, but that's a decision for another day).

This differs from the recommendation in two ways. The question comes at the first start and not only in Settings. And the computer asks a service of ours, never an outside one by itself.

## Why

The owner gave no reasons. What follows from the choice:

- An outside source sees our service and not the person's computer.
- We can add, change or drop a source without a new version of the system.
- If one volunteer's service goes away, location does not go with it.

## Details that are the coordinator's

- The switch is a real choice: nothing is sent before a person has said yes to it.
- Also with it on, the computer asks only while an app that was allowed wants the place.
- What an app gets is "about here", a square of about 5 km, as was proposed. The owner's words are "an approximate location".
- Our service keeps nothing of a single request, and passes on the numbers of the Wi-Fi boxes and never the address of the person's network. This is a proposal until the page about the service is written.

## What it costs

- **We hold what we did not hold before:** while a request is answered, our service sees which Wi-Fi boxes are near a person and the address of their network. That is a duty to keep it safe, and something to say plainly at the first start.
- **A service to run,** with a place, a name and a price that are not decided (Q403).
- beaconDB's coverage has been measured by nobody. Where it knows nothing, the answer is a town at best, from the address of the network.

## Refined by

[D565](D565-small-services-on-one-cloudflare-worker.md): the service runs on a Cloudflare Worker for now.

## Links

- [specs/03-app-model.md](../specs/03-app-model.md), section 3
- [D443](D443-what-the-first-dialog-asks.md): how an app asks. [D453](D453-a-small-server-says-whether-a-computer-is-online.md): the other small server of ours
- Tasks T2056 (location), T2329 (that other server)
