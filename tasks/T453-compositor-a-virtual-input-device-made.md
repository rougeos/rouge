---
id: T453
title: Compositor: a virtual input device made by an app is never taken as the seat's keyboard or pointer (D199)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-22
updated: 2026-12-28T02:39Z
---

## Goal

From the base system's decision D199 (the owner, answering T114's third question, relayed by the OS coordinator on 2026-12-22): an app that is allowed input devices may also create virtual ones, as a game launcher's controller support does; what it creates stays with that app and its sandbox.

The compositor's part: it never takes as a keyboard or a pointer a device that an app created. Today it takes every device the input library gives it on the seat, and nothing of ours creates one.

Open, and partly ours to weigh: a game launcher can turn a controller into key presses and pointer movement for games that take only those. With the rule, those no longer reach the game, unless the compositor delivers an app's virtual keyboard and pointer to that app's own windows only, which needs it to know who made a device.

Not urgent: no brick waits on it, and nothing can create such a device in a sandbox until the device approval (Q175) exists. It is designed with that dialog.

## Done when

- [ ] A written rule for which devices the compositor accepts as a keyboard or pointer, and how it knows who made a virtual one; agreed with the OS coordinator.
- [ ] The open point answered or put to the owner: an app's virtual keyboard and pointer delivered to that app's own windows only, or not at all.
- [ ] Built with a check (a virtual device made by another process is not taken as a keyboard); read by both outside readers before it merges. Checked by the coordinator and on main.

## Log

- 2026-12-23T23:01Z Looked at for tonight, left for later: nothing waits on it until an app can be approved for input devices (Q175). Since T838 no program of the signed-in person can make a virtual keyboard or mouse on the image, so today there is none to take.
- 2026-12-28T02:39Z assigned: kit-coordinator
