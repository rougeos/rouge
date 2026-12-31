---
id: T2246
title: Bluetooth: the bus file names what the sound server needs
status: done
owner: t2246-bt-rights
area: os
created: 2026-12-27
updated: 2026-12-28T06:04Z
parent: T193
---

## Goal

The system's bus file for Bluetooth names what the person's sound server asks of BlueZ, and nothing beside it. Pairing, forgetting and switching the radio stay with the system until the service for the menu bar is there.

This is the first half of what Kit's Bluetooth menu needs (T2224), and it stands by itself: nothing on the image but the sound server asks BlueZ for anything today.

## Done when

- [x] On an image, headphones of the test's virtual controllers are paired by the system, connected, played to and turned up and down by a person's session, as before
- [x] What else a person's program asks of BlueZ is refused, with a test that is red with the old file
- [x] Pairing over a restart still works (BT1 to BT3)
- [x] Whether the virtual controllers can pair with a number to compare is tried and written down for T2224

## Log

- 2026-12-27T23:43Z assigned: t2246-bt-rights
- 2026-12-27T23:47Z started
- 2026-12-27T23:47Z Branch base/bt-rights from base/joint-15. Read the sources the image has: BlueZ 5.88, PipeWire 1.6.11, WirePlumber 0.5.19, D-Bus 1.16.4. The image enables mpris-proxy at every sign-in, so its calls count too; obexd is started by nothing.
- 2026-12-27T23:51Z Pushed the test alone (BT4, image and that test): the run on BlueZ's own bus file, expected red, also lists what the sound server asks.
- 2026-12-28T00:38Z Waiting on the image job of run 52190709644: 47 min so far, 24 of them in its build step (usually about 14 in all).
- 2026-12-28T01:18Z Run 52190709644, BlueZ's own bus file: BT4 red as written (the calls that are the system's are not refused). The sound server's part passes: endpoints, a stream played, the headphones' volume following the session's, no refusal.
- 2026-12-28T01:18Z For T2224: yes, btvirt pairs with a number to compare: two bluetoothctl with --agent DisplayYesNo (one the default agent for the other side, one that calls pair), both shown 000000, the test answers yes, Paired true.
- 2026-12-28T01:18Z checked: Whether the virtual controllers can pair with a number to compare is tried and written down for T2224
- 2026-12-28T01:50Z checked: On an image, headphones of the test's virtual controllers are paired by the system, connected, played to and turned up and down by a person's session, as before
- 2026-12-28T01:50Z checked: What else a person's program asks of BlueZ is refused, with a test that is red with the old file
- 2026-12-28T01:50Z checked: Pairing over a restart still works (BT1 to BT3)
- 2026-12-28T01:50Z Run 52201283471, the new bus file: BT1 to BT4 green. In BT4 the sound server plays and sets the volume with no refusal, and 17 calls that are the system's each get the bus's Access denied. Full run next, with base/joint-15 merged in.
- 2026-12-28T01:54Z Read whole by the coordinator (the bus file, the element, BT4 and what run 52201283471 saw) and accepted; merged into the sixteenth joint branch, whose full run covers it.
  - A stream plays to virtual headphones and their volume follows; the bus refuses no call of the sound server's.
  - What is the system's (pairing, forgetting, searching, the radio) is refused to a person's programs. The pairing service comes next (T2252).
- 2026-12-28T03:08Z blocked: Accepted; lands with the sixteenth joint branch.
- 2026-12-28T06:04Z done

## Result

On main with the sixteenth joint branch. The bus file names what the sound server needs; pairing, forgetting and the radio are the system's.
