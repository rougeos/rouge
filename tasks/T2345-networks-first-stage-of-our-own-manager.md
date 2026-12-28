---
id: T2345
title: Networks, first stage of our own manager: the cable
status: in-progress
owner: t2345-cable
area: os
created: 2026-12-28
updated: 2026-12-28T14:10Z
parent: T1901
---

## Goal

The first stage of our own network manager (D461): the cable, on every computer. NetworkManager keeps Wi-Fi.

The owner on 2026-12-28, answering T1901: "option 1: Use systemd-networkd for the plumbing, and write the choosing ourselves".

For a person: on a network whose switch opens its port late, the computer is online a few seconds after it opens. Two cables, or a dock, are used in a sensible order.

One word on the computer says who is in charge of what, and there is a way back. A computer that can be reached only through its network goes back by itself when nobody confirms the change.

Whoever builds it has not read NetworkManager's code (D411).

## Done when

- [ ] The design stands in specs/ as its own page, with the stages, the tests and what networkd cannot do
- [ ] The tests that the design asks for before this stage pass on an image, on both architectures
- [ ] The way back works after a start without a network, shown by a test
- [ ] Both outside readers have read what runs with a right over the network, and their points are repaired
- [ ] The test PC has run on it, and came back by itself when the change was not confirmed

## Log

- 2026-12-28T09:49Z started
- 2026-12-28T09:56Z The design stands as a page, specs/42-networks.md, in one commit on base/networks-spec (7d6d67ba8, not pushed), for the coordinator to read.
  - check-sources: 34 passed, 0 failed, 3 not run on a Mac; tools/decisions: every record has its row.
  - Found on the way: the aarch64 image's kernel lacks the option for more than one route table over IPv4, which this stage needs. The x86_64 one has it. It belongs in the next kernel change (T1917).
  - The order of building for the first stage is written for the coordinator. No code yet.
- 2026-12-28T10:03Z The coordinator read the page and the order of building. Next: what apps are told about the network when only the cable is up under networkd; then the test's networks and networkd's files on base/networkd-cable.
- 2026-12-28T10:04Z The page is on main as specs/42-networks.md, and the order of building stage 1 is written.
  - Two short trials come first: what sandboxed apps are told when only the cable is up, and the route tables on aarch64, which need an option of the kernel (T1917).
  - The part in our network service waits for T2344, which changes the same files.
- 2026-12-28T10:24Z On base/networkd-cable (not pushed): networkd's files for a cable, the test's networks, and their checks are written. They run next in a container of the image; the first run waits for the shared lock.
- 2026-12-28T10:44Z At work again after a pause. First results in a container of the image: names, one family of addresses, an address that is taken, and 27 odd answers of an address server work with networkd's files. Three mistakes of the checks themselves are repaired, and they run again.
- 2026-12-28T11:14Z The checks of networkd's files wait for the shared lock: its one slot is held by a virtual machine's test, for up to two hours, and two jobs are before mine. The parts of under three minutes go through the lock for short jobs meanwhile.
  - What the source checks found is repaired: the new element is in the list of our own elements, and the image check knows its two files.
- 2026-12-28T11:26Z Trial 2a is answered: with a cable under networkd alone, a person's apps are told "online", as today. Measured with the portal of the finished image in a container, by our own program and by a program in a sandbox, in eight situations.
  - What decides it: the portal asks GLib, and GLib asks NetworkManager first. Our bus file closes NetworkManager to people, so GLib falls back to the kernel's routes, and any default route counts as online.
  - The control: root's portal, which may ask NetworkManager, says "offline" with the cable under networkd. So the bus must stay closed to people as long as both run.
  - Nothing to repair for stage 1. Seen beside it, and true today already: apps are never told that a connection costs money.
- 2026-12-28T12:03Z The checks found two faults in my own test network, and two things to know.
  - A cable that is put back became the first way out again for IPv4 and not for IPv6. The cause was a router that does not say its card's address: our kernel then never tries it while another way out works. Nearly every real router says it. The kernel option for preferred routers cures the rest; it goes to the coordinator for T1917.
  - networkd does not hear a refusal at its first renewal, because it listens at its own address alone. It has another address at seven eighths of the lent time, not within 10 s as specs/42-networks.md asks.
  - Compared with NetworkManager from outside, on the same 29 odd answers: the settings now follow the network's packet size and name endings, as today, and use one IPv6 address, as today.
- 2026-12-28T12:38Z Pieces 3 and 4 are committed on base/networkd-cable (7 files of settings, their element, the test's networks and three groups of tests), signed and not pushed: the coordinator reads them first.
  - Every part passes in a container of the test image on aarch64: late port, slow and odd servers, a taken address, renewal, kinds of address, a router that changes, name servers, two cables, and networkd killed 20 times beside 10,000 routes of others. The source checks pass.
  - Not run: a virtual machine, an image built with the element, x86_64.
- 2026-12-28T12:40Z The trial's open question is answered: with the cable under systemd-networkd, apps are told 'online' and 'offline' as today.
  - The settings for cables and three groups of tests are written and read; they run on an image next. The image does not start systemd-networkd yet.
  - When a cable has no address yet, it is asked for again every 4 seconds.
- 2026-12-28T12:47Z Pushed to base/networkd-cable: d5914d073, with main merged, the three points in specs/42-networks.md, and one list for the numbers of rules and tables. The run of base has the first virtual machine and x86_64 for the cable's tests; nobody has read it yet.
  - Still open: what networkd tells an address server of the computer's name, against today. The session ends here; the next step is to read that run.
- 2026-12-28T12:48Z The run's number is 52298120124.
- 2026-12-28T13:09Z assigned: t2345-cable
- 2026-12-28T13:10Z Piece 6's four questions are written for the coordinator. The unrun checks (late port, a router that hides its card's address, silence after a kill) and the name a computer says wait for the shared locks.
- 2026-12-28T13:27Z The cable on an image (run 52298120124): one check is false, a page within the limits on a network with both IPv4 and IPv6. The cause is being looked for.
- 2026-12-28T13:34Z Run 52298120124 is red in one check (both families): the pages were asked for about 1.4 s after the plug-in, before the IPv6 address was there; the test's far host closes such a connection at once. The check now waits for that address within the same 15 s. A measurement of the two addresses waits for the shared lock.
- 2026-12-28T14:10Z Measured in a container: IPv4 is there 1.0 to 1.5 s after the plug-in, IPv6 1.7 to 3.0 s. The repaired check passes; the commit is local.
