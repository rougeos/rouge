---
id: T1547
title: Sleep: the network address can be lost after several sleeps in a row
status: done
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-29T23:17Z
parent: T090
---

## Goal

After several sleeps close together, a computer may be left without its network address until someone reconnects it.

Seen on 2026-12-25 in an ARM virtual machine during the sleep rules' tests, not on a computer:
- when the next sleep came 0.3 to 2 seconds after a wake, the wired link had lost its IPv4 address within about a dozen sleeps, and did not get it back in over a minute;
- with about 7 seconds between sleeps, 16 of 16 kept it;
- telling the network service to configure the link again brings it back.

A person opening and closing a laptop's lid quickly could do the same. Which network software we ship is not decided (T197), so the first step is to know whether the fault is the network service's own or ours.

## Done when

- [x] The cause is known, from the network service's log and its source: ours, or the project's own
- [x] Tried on the test PC, a few minutes: does a real card do it
- [x] Tried with the other network software (T897)
- [x] Repaired, or on the list in os/docs/upstream.md, with a test if it is ours

## Log

- 2026-12-25T10:49Z Tried on the test PC (main's image b270bda2b): 24 sleeps of a few seconds in a row, twelve with one second awake between them and twelve with 0.3 seconds. The wired link kept its address through all of them, and never lost its carrier.
  - So it is not what a real computer with this card does. This image also lets the card wake the computer, which keeps its link up in sleep; a card without that right may differ, and is tried when the sleep rules (T090) are on the test PC.
  - Left: the virtual machine's case in the network service's log and source. It holds nobody up.
- 2026-12-25T10:49Z checked: Tried on the test PC, a few minutes: does a real card do it
- 2026-12-29T16:14Z started
- 2026-12-29T16:15Z Making the case again in a virtual machine, with the network service's log and the link's events
- 2026-12-29T17:01Z Happens again in the virtual machine with the network service that the first sighting used; its log points at what it does after a wake
- 2026-12-29T17:12Z Cause seen: the network service's own handling of the wake; checking it with a trial that turns on that one thing and one that avoids it
- 2026-12-29T17:24Z The cause is the network service's own: after a wake it can drop the request for the address and not ask again. Its project knows it and has a repair waiting to be merged. A small setting of ours avoided it in the trial
  - The network software that today's image starts kept its address in every try
- 2026-12-29T17:42Z Trials done, the trial machine removed. A proposal for the list of other projects' faults goes to the coordinator; nothing was reported anywhere
- 2026-12-29T17:42Z checked: The cause is known, from the network service's log and its source: ours, or the project's own
- 2026-12-29T17:46Z checked: Tried with the other network software (T897)
- 2026-12-29T17:46Z The cause lies in the network service of systemd, which today's image does not start: at a wake it sets the connection up again and forgets to ask for an address. NetworkManager, which does start, kept its address in about 100 sleeps.
  - A repair is already proposed in that project; it is on our list in os/docs/upstream.md, which comes with image 29. The task closes then.
- 2026-12-29T21:36Z blocked: Built and read; in image 29, whose full run is going. Closed or tried further once it is on main.
- 2026-12-29T23:17Z checked: Repaired, or on the list in os/docs/upstream.md, with a test if it is ours
- 2026-12-29T23:17Z done

## Result

The cause is in the network service of systemd, which today's image does not start; the one that starts kept its address in about 100 sleeps. It is on our list of other projects' faults (os/docs/upstream.md), on main with image 29.
