---
id: T2224
title: Menu bar: Bluetooth, with pairing
status: in-progress
owner: t2224-bluetooth
area: kit
created: 2026-12-27
updated: 2026-12-27T23:57Z
blocked: Waits for the network menu's round (T1897), whose look the Bluetooth menu takes, and for the base's interface file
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

## Log

- 2026-12-27T23:39Z assigned: t2224-bluetooth
- 2026-12-27T23:39Z started
- 2026-12-27T23:43Z Agreed with the base's coordinator: the service between the desktop and the Bluetooth daemon is the base's to build, as with networks; the desktop's page says what it needs of it.
  - The base first lets the bus file name what the sound server needs (T2246).
  - Two questions for the owner come with the page: where pairing happens, and who may forget a device that others use too.
- 2026-12-27T23:45Z The proposal is written and read once against its sources: kit/docs/proposals/bluetooth.md on kit/t2224-bluetooth. No code and no trial. Waiting for kit-coordinator's reading.
- 2026-12-27T23:57Z The page is on main (e1937fc30): `kit/docs/proposals/bluetooth.md`. The base's coordinator has it for the interface file.
  - The two questions for the owner come with the look of the bar's menus, after the network menu's round (T1897).
- 2026-12-27T23:57Z blocked: Waits for the network menu's round (T1897), whose look the Bluetooth menu takes, and for the base's interface file
