---
id: T1901
title: Networks: a manager of our own, designed
status: in-progress
owner: t-network-notes
area: os
created: 2026-12-27
updated: 2026-12-27T21:00Z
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
- 2026-12-27T19:33Z The stages are set, and the design is written.
  - 0: a small trial in a virtual machine. 1: the cable only, on every computer, beside NetworkManager. 2: Wi-Fi as today; after its tests NetworkManager may go. 3: phone hotspots and the rest of hotel Wi-Fi. 4: networks of an organization. 5: synchronized networks, once there is a store for them.
  - The 31 tests of the notes are repaired as the second reading says, with numbers and where each runs, and ten new ones are added.
- 2026-12-27T19:33Z Ready to be read: the design (build/t1901/design.md) and, apart, the private points.
  - Nothing was tried on a running system; the page says what rests on reading alone.
  - Three choices are written for the owner: how much of it is ours, which networks follow a person to their other computers, and whether the computer uses the phone's internet without asking.
- 2026-12-27T19:34Z The design is read by the coordinator. We write the part that decides; systemd's own services, which are in the image, get addresses and look up names, and the Wi-Fi helper does the handshake.
  - All four wishes (synchronized networks, hotspots, hotels, organizations) are decisions, so none needs an address client of our own.
  - Next is a trial on an existing image in a virtual machine: whether networkd asks again for an address when its file is written anew, without losing the one it has. The owner is asked about the way after that.
- 2026-12-27T19:37Z The design was read by the coordinator: the recommendation, the stages and one deciding process stand. Five points of the page are corrected (what leaving a network does, the order of choice, mobile modems, when the owner is asked what, and what holds without a check server).
  - Next: the trial, stage 0. It runs by hand on an image that exists, in a branch that never lands (base/networkd-trial).
- 2026-12-27T19:42Z The trial's first pass is started: each of its six points once, with everything recorded, on the image of run 52138384319 (green, the thirteenth joint branch).
- 2026-12-27T20:14Z The first pass of the trial is read (run 52161348039, one round of each point).
  - Held: an address after a late port (2.6 s after it opened), 11,000 foreign routes over a restart, and the Wi-Fi helper under its own user, also when NetworkManager starts it.
  - A fault of the trial's own router: it did not say that it is a router, so networkd rightly dropped its IPv6 route. All IPv6 figures of this pass are void, and point 2 did not run. Mended.
  - Seen, to be measured again: old connections stall when only the rank changes, but go on with a route table for each link.
  - Seen: after a move to another address range the old IPv6 address stays. A second try begins the link afresh in that case.
  - Seen: networkd killed by force comes back only after 45 s. systemd's own companion unit waits for it in its stop command. A second try leaves that command out.
  - The next run has the full counts for points 1, 5 and 6, and one more single pass for 2, 3 and 4.
- 2026-12-27T20:28Z The second pass is read (run 52165249872; points 2, 3 and 4, one round each). The full counts are started.
  - Point 2: written anew under two downloads, nothing breaks and no packet is lost.
  - Point 3: with the rank alone, new connections move within 0.02 s, but old ones stall: the kernel sends them out by the new first link. With a route table for each link they go on.
  - Point 4, one address range: the address is kept, one packet lost.
  - Point 4, another range: re-reading the file brings the new old-family address in 0.1 s, but keeps the dead IPv6 router beside the new one, and IPv6 stays broken. Beginning the link afresh once the range turns out to be another mends it: all well after 1.1 s.
- 2026-12-27T20:49Z Point 6 passes: the Wi-Fi helper under a user of its own, with two rights (runs 52161348039, 52165249872 and 52166969116).
  - 140 joins of 140, over the three kinds of password networks, open and encrypted open, each followed by a move between two base stations. Half of them with the unit locked down as well.
  - It also works with NetworkManager in place, 12 joins of 12, also when NetworkManager has to start it over the bus.
  - It needs one line in the bus's rule file, and one kernel setting left writable for it.
- 2026-12-27T21:00Z Points 1 and 5 are read with their full counts (run 52165249872).
  - Point 1: an address within 4.2 s of the port opening, 20 of 20. A server that takes 4 s or 10 s to answer: an address within 39 s and 55 s, always.
  - To compare, networkd left alone was even quicker, but by luck: it remembered an earlier address, and one of its own questions fell just after the opening. A first visit, without an earlier address, is measured now.
  - Left alone it gives up asking for an IPv6 router after 12 s, so a late port leaves IPv6 out until the router speaks by itself.
  - Point 5: 10 restarts of 10 without one lost packet; none of 11,000 foreign routes changed.
  - Beyond the question, networkd killed by force: back after 45 s because of its companion unit, after 0.2 s without that unit's stop command. Its address is made anew, and with it goes another program's route that ran over the same router.
