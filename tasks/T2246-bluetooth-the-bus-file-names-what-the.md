---
id: T2246
title: Bluetooth: the bus file names what the sound server needs
status: queued
owner: t2246-bt-rights
area: os
created: 2026-12-27
updated: 2026-12-27T23:43Z
parent: T193
---

## Goal

The system's bus file for Bluetooth names what the person's sound server asks of BlueZ, and nothing beside it. Pairing, forgetting and switching the radio stay with the system until the service for the menu bar is there.

This is the first half of what Kit's Bluetooth menu needs (T2224), and it stands by itself: nothing on the image but the sound server asks BlueZ for anything today.

## Done when

- [ ] On an image, headphones of the test's virtual controllers are paired by the system, connected, played to and turned up and down by a person's session, as before
- [ ] What else a person's program asks of BlueZ is refused, with a test that is red with the old file
- [ ] Pairing over a restart still works (BT1 to BT3)
- [ ] Whether the virtual controllers can pair with a number to compare is tried and written down for T2224

## Log

- 2026-12-27T23:43Z assigned: t2246-bt-rights
