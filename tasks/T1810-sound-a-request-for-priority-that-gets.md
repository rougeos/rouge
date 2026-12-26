---
id: T1810
title: Sound: a request for priority that gets lost
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T22:18Z
parent: T1717
---

## Goal

Every sound thread that asks for priority gets it, each time the sound services start.

WirePlumber, the program that decides which device plays what, opens two connections to the sound server, each with a thread of its own. On the test PC, about once in 16 quick restarts, the second thread stays without priority. The program sent its request, and the service that grants it logged neither a yes nor a no.

That thread carries the sound of Bluetooth devices. Our own image test asks for priority on every one of these threads, so it could fail at random too.

## Done when

- [ ] It is known why the request gets lost, from the source and from a trial that shows it
- [ ] Repaired in the smallest way, and 60 quick restarts on the test PC leave no thread without priority
- [ ] If the fault is another project's, its row is in os/docs/upstream.md

## Log

- 2026-12-26T22:18Z started
