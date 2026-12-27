---
id: T1901
title: Networks: a manager of our own, designed
status: in-progress
owner: t-network-notes
area: os
created: 2026-12-27
updated: 2026-12-27T19:28Z
parent: T197
---

## Goal

A network manager of our own, which one day takes NetworkManager's place behind the same service (D411). This task ends with a design; nothing is built in it.

The owner, 2026-12-27: "Let's do networkmanager to unblock, but let's start another track to do our own. We'll want to support things like cloud syncing, auto hotspot connect, more seamless hotel wifi connect, auto enterprise provisioning, and having full control will pay off down the road."

Reading and writing are kept apart. One reader studies NetworkManager's code and writes down, in words of their own, which difficult situations exist and what works in them. Whoever designs and writes ours does not read that code.

## Done when

- [x] Notes on difficult networks: each situation, how it shows, what works in it, with no code, name or structure of another program
- [x] What macOS, ChromeOS, Android and Windows do for sign-in pages, hotspots, synchronized networks and networks of an organization
- [ ] A design with its parts, its stages, and the tests that say when it may take NetworkManager's place
- [ ] The choices that are the owner's, few and each with a recommendation

## Log

- 2026-12-27T01:47Z started
- 2026-12-27T01:48Z Reader: release notes and code of the reference manager studied; now public sources for other systems and standards
- 2026-12-27T01:51Z Reader: situations written (part 1); now other systems, the test list and sources
- 2026-12-27T01:52Z Reader done: notes.md and sources.md under build/t1901 (situations, other systems, test list); checked for copied expression. Design and owner choices not started
- 2026-12-27T01:56Z The notes on difficult networks are written: 60 situations, what other systems do, what is hard in order, and 31 tests that a manager of our own must pass before it takes over.
  - Read in part by the coordinator: facts and behaviour, no expression of the other program found.
  - Before the design relies on them: a second reader, and the sources that were cited from memory are opened.
  - The design waits until the service of ours is in the image (T898); it is not on the way of anything.
- 2026-12-27T01:56Z checked: Notes on difficult networks: each situation, how it shows, what works in it, with no code, name or structure of another program
- 2026-12-27T01:56Z checked: What macOS, ChromeOS, Android and Windows do for sign-in pages, hotspots, synchronized networks and networks of an organization
- 2026-12-27T04:56Z blocked: The notes are written. The design of our own manager starts once the service of T898 is in the image, and a second reader goes over the notes before it.
- 2026-12-27T18:57Z Seen on a real network: after the cable's link comes up, a switch can keep its port closed for the first twenty to thirty seconds (spanning tree), at every start and every wake.
  - Nothing comes in during that time, so the first requests for an address are lost. The usual client waits twice as long after each try, so the address comes well after the port has opened.
  - For our own manager: ask again at once when the first packet of anybody's comes in on a link that has no address yet. It costs nothing while the port is closed, and brings the address as soon as the network is there.
  - NetworkManager has no such setting; nothing is changed there.
- 2026-12-27T19:12Z unblocked
- 2026-12-27T19:12Z started
- 2026-12-27T19:12Z Second reading of the notes started: cited sources to be opened and checked, gaps to be looked for.
- 2026-12-27T19:12Z The service of T898 is in the image. A second reader goes over the notes now: the sources that were cited from memory are opened, and what is missing is named.
- 2026-12-27T19:17Z Sources opened (standards, vendor pages, the Wi-Fi helper's own files). Faults found, the main ones:
  - With no country set, Linux allows our hotspot on 2.4 GHz channels 1 to 11 only, not on 5 or 6 GHz.
  - A network can push routes or names that get around a full VPN.
  - The address-conflict probe takes seconds, not a fraction of one.
  - For the slow-switch case: a closed port already sends the switch's own messages, so 'first packet' must skip those.
- 2026-12-27T19:17Z Second reading done: build/t1901/second-reading.md (faults, missing situations, test list, confirmed claims, what stayed unverified). The notes themselves are unchanged.
- 2026-12-27T19:18Z Read by the coordinator: about 50 claims checked, 19 of them wrong, unproven or badly cited, and nine situations that were missing. The design starts from the notes and this second reading together, by somebody who has read no code of the reference manager.
- 2026-12-27T19:18Z The design is being written (by somebody who has read no code of the reference manager). Read so far: the notes, their second reading, the service of T898, the pages on sign-in pages, VPN apps and a network per person. Next: what systemd's own network programs do and do not do, from their manuals and source, for the comparison.
- 2026-12-27T19:28Z The comparison is done. It leans to: our own program decides, and programs that are in the image already do the rest.
  - Addresses, routes and names: systemd's networkd and resolved. The Wi-Fi handshake: wpa_supplicant.
  - Why: from the manuals and the source, networkd covers most of the address situations in the notes, and our program then needs no right over the network itself.
  - What it cannot do: programs that only speak the old internet protocol on a network that only has the new one, and the same new-protocol address as the present manager gives.
  - Read from source, not tried: asking again for an address at once by writing the link's file anew. The page describes a small trial for that.
