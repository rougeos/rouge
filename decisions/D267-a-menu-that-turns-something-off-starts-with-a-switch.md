---
id: D267
title: A menu that turns something on or off starts with a switch
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D268]
refines: [D210]
specs:
  - specs/02-desktop-environment.md
---

# D267: A menu that turns something on or off starts with a switch

The menu of the Wi-Fi item starts with the word "Wi-Fi" and a switch, with the networks below it. Turning the switch leaves the menu open. The menu is the same one in the menu bar and in the Control Center. The Bluetooth menu is made the same way.

**Status:** decided by the owner on 2026-12-28, in task T1897. The Wi-Fi menu is built. The other points of the Bluetooth menu were decided later the same day ([D268](D268-bluetooths-menu-connects-what-is-paired.md)).

## Context

[D210](D210-status-items-classic-plus-a-control-center.md) gave the menu bar its items with menus of their own, and the Control Center its tiles, which open the same menus. The Wi-Fi item was the first to be made real, on a network service of our own.

A menu in our framework had only rows that do something and close it. So the first version began with a row that said what a press would do, "Turn Wi-Fi Off", and closed the menu.

## The options

1. **A row that names the action,** as in the first version, and as older macOS had it.
2. **A row with a switch,** as macOS has it now. Chosen.

## The owner's answers

To the first version:

> Let's have a toggle like macOS to turn on/off, not this weird first item.

To the second, with the switch:

> Yes that's good. Ship it!

> (Same for bluetooth of course).

## Why

The owner gave macOS as the reason. It is also what the study of the status items had written down for both menus before they were built (`kit/design/status-items.md`).

## Taken with it

Two smaller points stood in the same message as the second version, each with a suggestion. The owner approved the whole and said nothing of them apart, and they were built as suggested:

- **A join that fails is told in a notification,** since the menu is closed by then.
- **The tile in the Control Center stays lit while Wi-Fi is on,** also with no network joined. The text under it says which it is.

## What it costs, and what follows

- A menu can now hold a row that stays open when it is pressed. It is a kind of row that any app's menu can have, for what turns a thing on and off and heads what stands below it.
- On macOS, where our apps use the system's own menus, that row is an item with a check.
- The list under the switch must not move under the pointer while the menu is open. Networks that appear are added at the end.
- A network that needs a password is listed, and cannot be joined from the menu until the password field is there.

## Links

- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md): the desktop
- `kit/design/status-items.md`, sections 4.1 and 4.4: the Wi-Fi and the Bluetooth item
