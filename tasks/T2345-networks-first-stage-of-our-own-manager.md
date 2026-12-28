---
id: T2345
title: Networks, first stage of our own manager: the cable
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T11:14Z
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
