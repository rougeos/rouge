---
id: D268
title: Bluetooth's menu connects what is paired, and pairing is only in Settings
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D210, D267]
specs:
  - specs/02-desktop-environment.md
  - kit/design/status-items.md
---

# D268: Bluetooth's menu connects what is paired, and pairing is only in Settings

The menu of the Bluetooth item starts with its name and a switch, with the devices that are paired below. A press on a device connects or disconnects it. The menu has no way to add a device: pairing is done only in Settings.

**Status:** decided by the owner on 2026-12-28, in task T2224. The menu is built. It has not been tried on an installed system.

## Context

[D210](D210-status-items-classic-plus-a-control-center.md) gave the menu bar a Bluetooth item and the Control Center a tile, which open one menu. [D267](D267-a-menu-that-turns-something-off-starts-with-a-switch.md) settled the switch at its top, when the owner approved the Wi-Fi menu:

> (Same for bluetooth of course).

Two questions stood with the drawing: where a new device is added, and who may forget a device that others use too.

## The decision

- **The menu** lists each paired device with its icon, its name and whether it is connected. A press connects or disconnects.
- **It is the same menu** in the bar and in the Control Center. A computer with no Bluetooth has no item.
- **The icon** shows whether Bluetooth is on or off. The drawing that the owner approved has no sign for "a device is connected".
- **Before the computer's only keyboard stops working,** because Bluetooth is switched off or the keyboard is disconnected, the menu says so and asks once more.
- **Pairing is only in Settings.** The menu has no "Add Device…".

Who may forget a paired device is the second answer, and has its own record: [D465](D465-who-saved-a-network-may-forget-it.md). Forgetting is in Settings.

## The options

For adding a device:

1. **A small window that opens from "Add Device…" in the menu.** The coordinator recommended it, because Bluetooth would then be complete before Settings exists.
2. **Only in Settings.** Chosen. Until there is a Settings app, no new device can be added on the desktop.

## The owner's answers

To where a device is added:

> 1. Only in settings.

To the menu as drawn:

> For the bluetooth menu that's good as-is, because this is a design system issue.

The "design system issue" is the check mark on a connected device. The owner had said that with only one row checked, people might think that only one can be.

## Why

The owner gave no reason for keeping pairing in Settings.

## What it costs

- Until Settings has its Bluetooth page, a new headset, mouse or keyboard cannot be paired on the desktop.
- A person who expects to add a device from the menu does not find it there.

## Open

- How a menu shows that more than one of its rows is on. It is a question for every menu of the kind, with a task of its own (T2360).

## Links

- [bluetooth.md](../kit/docs/proposals/bluetooth.md): the service under the menu, pairing and sound
- `kit/design/status-items.md`, section 4.4: the Bluetooth item
