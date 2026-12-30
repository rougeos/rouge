---
id: T2790
title: Dock: full height of the dock is clickable for the item at that position
status: in-progress
owner: apps-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T12:24Z
parent: T780
---

## Goal

Owner feedback (2026-12-30):

"Same feedback for the dock that I gave for the menu bar: the full height of the dock should be clickable for the item at that location, even more so since we display the tooltip for the full height."

Despite T2469 extending the strip under an item, clicking across the full vertical height of the dock at an item's horizontal position (above the icon inside the dock's top padding, over the icon, and below down to the bottom of the dock / screen edge) does not consistently activate the item even though hovering anywhere in that vertical span already shows the item's tooltip.

Make the entire vertical height of the dock clickable (primary click and right click) for the item at that horizontal position, matching the tooltip hit area and the menu bar fix.

## Done when

- [ ] Primary click and right click anywhere along the full vertical height of the dock (top edge through icon to bottom edge / screen edge) activate the item at that horizontal position
- [ ] The clickable hit area matches the vertical span that displays the item's tooltip
- [ ] Checked on both architectures with regression tests covering top edge, bottom edge, and gaps between items

## Log

- 2026-12-30T12:24Z started: The lead coordinator delegated this temporarily to Apps. Checking what T2469 covered at the screen edge and where both buttons miss a dock item. Branch kit/t2790-dock-full-height. Kit reviews and lands.
