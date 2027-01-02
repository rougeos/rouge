---
id: T2979
title: Top menu bar: larger icons, sizes to compare (design round)
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T21:34Z
waiting: the owner
preview: canvas kit/t2979-menu-icons: Menu bar: icon size
---

## Goal

The icons in the bar at the top of the desktop get bigger. The owner chooses the size from a focused preview.

Owner, 2026-12-31:

"We need to make menu icons bigger. Let's get an agent to give me options in a task."

Owner, 2026-12-31:

"No, I meant top menu bar icons sorry."

The preview shows the real bar over wallpapers, in light and dark, with today's size and larger ones under one another:

- the system icon at the left, and the status icons at the right (Wi-Fi, Bluetooth, sound, battery, Now Playing, an app's own);
- the bar's height, the icons on the middle line of the text, their strokes and the space between them;
- the hover and pressed shapes, and the area that takes a click.

The icons inside dropdown and context menus stay as they are. The shipped bar does not change before the owner has chosen.

## Thread

- 2026-12-31T23:29Z agent, iteration 1: The top bar with today's icons, 16 points, and under it 17, 18, 19 and 20. First over a dark wallpaper, then the same over a light one.
  - The bar stays as tall as it is at every size, the lines stay as thick as today, and the area you can click only gets wider.
  - The system icon at the left, the apps' own icons and the orange microphone grow with the rest.
  - The picture and the moving bars of Now Playing are as today.
  - I would take 18: clearly bigger, and still calm beside the text. At 20 the orange microphone and the apps' icons begin to stand out more than the rest.
  - Not looked at yet: a narrow screen with many app icons. Larger icons take more room there: the right side gets about 17 points wider at 18, and 30 at 20.
  - Your turn: which size? And should the picture in Now Playing grow too?

## Done when

- [ ] An Open Preview shows the top menu bar with today's icons and with larger ones, in light and dark, over realistic wallpapers
- [ ] The owner's choice is in the log in their words, and is applied and tested

## Log

- 2026-12-31T23:23Z started
- 2026-12-31T23:23Z Owner clarification, 2026-12-31: "No, I meant top menu bar icons sorry." Scope is the top desktop menu bar icons (status/system icons in the top bar), NOT dropdown MenuList item icons.
- 2026-12-31T23:24Z reworded the title; it was: Menus — Compare larger menu icon sizes (design round)
- 2026-12-31T23:24Z reworded the goal; it was:
  - Run a focused Open Preview design round comparing larger icon sizes in menus (currently 14 pt in MenuList, kit/packages/components/src/menuList.tsx) so the owner can choose the new size.
  - Owner, 2026-12-31:
  - "We need to make menu icons bigger. Let's get an agent to give me options in a task."
  - Show realistic menus side by side in light and dark mode (e.g. a File/context menu with monochrome line icons, an Open With / app-icon menu, a submenu with checkmarks and shortcuts, and a destructive row):
  - Current baseline (14 pt) beside larger candidates (for example 15 pt, 16 pt, 17 pt, and 18 pt — checking row height 24 pt vs slightly taller if needed, icon stroke weight, checkmark/submenu-chevron proportions, and icon-to-label gap).
  - Keep the preview focused on the menu icon size decision; do not change shared menu metrics on main until the owner picks an option in the thread.
  - Also clarify in the thread whether the owner wants the new size applied to dropdown/context menu item icons only, or also to top menu-bar status icons.
- 2026-12-31T23:24Z reworded item 1 of 'Done when'; it was: Publish a focused Open Preview comparing current 14 pt menu icons against larger size options (e.g. 15, 16, 17, 18 pt) in light and dark mode across realistic menus
- 2026-12-31T23:24Z reworded item 2 of 'Done when'; it was: Record the owner's chosen menu icon size in the task log and apply it with full tests once approved
- 2026-12-31T23:24Z Scope changed. Owner, 2026-12-31, passed on by lead-coordinator: "No, I meant top menu bar icons sorry."
  - The round is now about the icons in the desktop's top menu bar. Icons in dropdown and context menus stay as they are; the uncommitted menu work is undone.
- 2026-12-31T23:29Z Built the entry "Menu bar: icon size" on kit/t2979-menu-icons (7d2adde3b9, pushed): the bar as shipped (16 pt) over 17, 18, 19 and 20 pt, on a dark and a light wallpaper.
  - Checked off screen: type check passes, the menu bar's 65 unit tests pass, the existing menu bar pictures are the same as without the change. Waiting for the coordinator to look; no preview set, nothing posted in the thread.
- 2026-12-31T23:29Z assigned: kit-coordinator
- 2026-12-31T23:29Z preview: canvas kit/t2979-menu-icons: Menu bar: icon size
- 2027-01-01T21:34Z Open Preview works again: it refused the owner's press on branches with the window rule of T2924, since the Tasks app has been open from before that rule. Repaired on main (85199e2de9)
