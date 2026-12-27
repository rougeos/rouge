---
id: T2224
title: Menu bar: Bluetooth, with pairing
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T22:01Z
parent: T193
---

## Goal

There is no way to pair headphones, a mouse or a keyboard today, though the image has everything below it (BlueZ, and paired devices that survive a restart).

D210 gives Bluetooth a menu in the bar and a tile in the Control Center. The page is `kit/design/status-items.md`, section 4.4. Pairing shows a number to compare, or one to type, in the desktop's own dialog.

It begins with a study and a design page: the way to the service under it is the part to settle first.

## Done when

- [ ] A person switches Bluetooth on and off, pairs headphones, a mouse and a keyboard, and connects or forgets them, from the menu bar
- [ ] Which program asks the computer for a pairing, and what other programs may do with it, is agreed with the base's coordinator and read by both outside readers
- [ ] A name of a device is in no log
- [ ] The look is right by the owner's word; checks against the test image's virtual controller, then a real headset on a real machine
