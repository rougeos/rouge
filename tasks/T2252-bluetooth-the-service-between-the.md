---
id: T2252
title: Bluetooth: the service between the desktop and BlueZ
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-28T01:56Z
parent: T193
---

## Goal

A small service of ours stands between the desktop and BlueZ, in the manner of the network service (os/services/network). It holds the one pairing agent and answers a pairing only while the person at the screen has asked for one.

What the desktop needs of it is in Kit's page, kit/docs/proposals/bluetooth.md, sections 2 to 4 (T2224).

The interface file and its examples come first. Kit reads them before anything is built.

## Done when

- [ ] The interface file with its file of examples is agreed with Kit
- [ ] Tests with the virtual controllers: each call and each end, who is refused, a pairing nobody asked for is refused, a restart of either service
- [ ] No name and no address of a device in the journal or in a file that everybody reads
- [ ] Both outside readers have read it, and their points are repaired
- [ ] Headphones, a mouse and a keyboard on a real machine

## Log

- 2026-12-28T01:56Z started
- 2026-12-28T01:56Z Step 1 pushed to base/bluetooth-service: the interface file (varlinkctl 257 validate-idl passes), 65 examples, os/docs/bluetooth-service.md. Nothing is built. The two questions for the owner stay open in the text with their leans.
