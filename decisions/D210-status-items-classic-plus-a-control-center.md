---
id: D210
title: The menu bar's status items, classic items with their own menus, plus a Control Center
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D266, D267, D268]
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

## Refinement, 2026-12-26: no icon of its own, and the design as approved

The Control Center was worked out with the owner in the canvas together with the notifications' column (task T203, D207). The owner closed the round on 2026-12-26 with two remarks. The first, at 08:24Z, on how the column's content appears:

> In terms of standard animation I was talking about the motion. I do want the blur.

The second, at 08:30Z, on the whole:

> Yes, let's add the blur to the notices and banners too. And let's actually expand the standard animation library to have entrance/exit standard animations with and without blur so that other apps can benefit. Rest of design is good. Let's ship that for not. We'll iterate for details later.

**What this settles:**

- **The clock opens it; the bar has no icon for it.** The owner, 2026-12-21: "Let's have a combined center + clock button.", and 2026-12-23: "Let's try with just the time at the top, without the control center icon." This replaces "behind one icon in the bar" in the decision and "one column, two ways in" in how it was read. The Control Center is the top of the one column the clock opens, above the notifications.
- **A tile's menu is its status item's menu.** The owner, 2026-12-21: "For the Wifi/Bluetooth/etc menus, we'll just use the same dropdowns/popovers that we'll use for the status icons. This way we don't introduce different UI."
- **The layout is wide tiles in two columns**, each with its name and its state. A tile that is busy moves nothing.
- **The brightness and the volume are the system overlay turned over**: the pill in the accent, its icon and its line in black ("The inverted overlays work.", 2026-12-21).
- **It appears with the column, on the standard motion with a blur.** On 2026-12-23 the owner's remark that the panel's animations were not the standard ones was read as a word against the blur too, because the standard has none. That was a mistake: the remark was about the motion.

Of "Still open" above, the icon and the layout are settled. The first set of items and tiles, and where the power commands go, stay open.

## Refinement, 2026-12-28: the power commands have their menu

Restart, Shut Down, Sleep, Lock Screen and Sign Out are in a menu at the bar's start, which Control-Escape opens too ([D266](D266-one-menu-holds-restart-and-the-windows-close-first.md)). The first set of items and tiles stays open.

## Refinement, 2026-12-28: a menu with a switch

The menu of an item that turns something on or off starts with its name and a switch, and stays open when the switch is turned ([D267](D267-a-menu-that-turns-something-off-starts-with-a-switch.md)). Wi-Fi is the first, Bluetooth is made the same way.

## Refinement, 2026-12-28: Bluetooth's menu

The Bluetooth menu connects and disconnects what is paired, and has no way to add a device: pairing is only in Settings ([D268](D268-bluetooths-menu-connects-what-is-paired.md)).

## Links

- `kit/design/status-items.md` (the inventory and the question, section 6) and `kit/design/notifications.md`, sections 14 and 15 (the Control Center, and the design as approved).
- The canvas, Prototypes / Desktop: "Desktop: Control Center" and the two entries after it; "Desktop: notifications and controls on black".
- Tasks T193 and T203. D207, the column on black.
