---
id: D210
title: The menu bar's status items, classic items with their own menus, plus a Control Center
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/02-desktop-environment.md
  - kit/design/status-items.md
  - kit/design/notifications.md
---

# D210: The menu bar's status items, classic items with their own menus, plus a Control Center

**Decision.** The status items at the end of the menu bar work as on the classic Mac: each opens its own menu. Bluetooth, brightness, night light, Do Not Disturb and accessibility are tiles in one gathered panel, a Control Center, behind one icon in the bar. The items that need quick access stay in the bar and also get larger controls in the Control Center.

## Context

The menu bar (D80) ends with status items and the clock. Task T193 made an inventory of twenty candidate items (`kit/design/status-items.md`), each with what macOS, Windows 11 and GNOME show and what we would show, and put the question of how they should work to the owner. In every option the camera, microphone, screen and location indicator, the background-apps indicator and the clock are always there, and nothing changes on hover.

## Options considered

1. Classic Mac (recommended by the agent): each item opens its own menu. By default network, sound, battery, Bluetooth and the clock, plus the input source when you have two. The clock opens the calendar, notifications and Do Not Disturb. Brightness, accessibility and the like are items you add in Settings. Lock, sleep, restart and shut down go in a system menu at the bar's start, like the Apple menu.
2. Classic plus a Control Center: the same, but Bluetooth, brightness, night light, Do Not Disturb and accessibility are tiles in one gathered panel behind one icon, as macOS does today. Fewer icons, two presses to most controls.
3. One gathered panel, as Windows 11 and GNOME: network, sound and battery are one button that opens a panel of toggles and sliders, with the power commands in it. The clock opens the calendar and notifications.
4. Build the first two in the canvas with made-up state, and choose by looking.

## The decision, in the owner's words

Owner, 2026-12-21, answering T193 with its option 2 ("Classic plus a Control Center"):

> Some icons that need quick access are directly in the menu bar, but they'll also get larger controls in the control center (another task tracks the control center I believe).

## How it is read (the coordinator's design, to be corrected by the owner if wrong)

- **The bar** keeps its own items, each with its own menu: network, sound, battery, Bluetooth and the clock, and the input source when there are two, as in option 1.
- **The Control Center** holds tiles for Bluetooth, night light, Do Not Disturb and accessibility, the brightness, and larger controls for items that are also in the bar: the network, the sound with its output device, the battery.
- **The Control Center is the quick controls at the top of the notifications' column on black (D207)**: one column, two ways in. The clock opens it on the notifications; the Control Center's icon, before the clock, opens the same column on its controls. This is the coordinator's proposal, built in the canvas, and is the owner's to confirm.
- Its design, after Android's quick settings as the owner asked on T203, is in `kit/design/notifications.md`, section 14.

## Why

The owner gave no reason beyond the words above; option 2's own description says what it offers ("Fewer icons, two presses to most controls"). None is added here.

## Costs and consequences accepted

- Some settings have two places, a menu in the bar and a control in the Control Center, which must always agree.
- The panels need services the image does not have yet (the network daemon, BlueZ, a power-mode service, geoclue for night light's schedule): `kit/design/status-items.md`, section 7, for the OS coordinator.

## Still open

- The first set of items in the bar by default, and the first set of tiles in the Control Center.
- The Control Center's icon and its place in the bar.
- The Control Center's layout (three are in the canvas; wide tiles in two columns proposed).
- Whether the power commands go in a system menu at the bar's start, as option 1 described.

## Links

- `kit/design/status-items.md` (the inventory and the question, section 6) and `kit/design/notifications.md`, section 14 (the Control Center).
- The canvas, Prototypes / Desktop: "Desktop: Control Center (compare)" and the two entries after it; "Desktop: notifications and controls on black (compare)".
- Tasks T193 and T203. D207, the column on black.
