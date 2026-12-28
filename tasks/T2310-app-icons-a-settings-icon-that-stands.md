---
id: T2310
title: App icons: a Settings icon that stands out in the dock
status: in-progress
owner: t224-icons
area: kit
created: 2026-12-28
updated: 2026-12-28T06:25Z
parent: T224
---

## Goal

The Settings icon stands out from the dock's material as well as Files' blue does, over every wallpaper, in light and dark.

The owner, 2026-12-28, in T780's thread: "Settings icon is the only one that lacks contrast a little, get the coordinator to have the icons agent to give me more options."

What the round shows:

- four or five options that differ in what matters (the tile's color, the gear's color, a light or a dark tile, another sign than a gear), not five grays;
- each over the six wallpapers, light and dark, beside its neighbors in the dock, and at 16, 40, 48, 64 and 96;
- the contrast of the tile against the dock's material, for today's icon and for each option.

A second question in the same round: Browser and Terminal in dark, with and without a thin lighter edge. The dock's agent found them close to the dock's own color (T780); the owner has said nothing on it.

## Done when

- [ ] Today's icon and each option measured against the dock's material, over the six wallpapers, light and dark; the numbers are on the page
- [ ] Four or five options that really differ, in the dock beside their neighbors and at 16, 40, 48, 64 and 96, in a canvas entry of their own
- [ ] The owner picks one
- [ ] The chosen icon replaces today's in kit/design/app-icons, with its rule in app-icons.md, and is drawn by the dock

## Log

- 2026-12-28T06:24Z started
- 2026-12-28T06:25Z Measured first: each app icon's tile against the dock's material (as it is on main since T1604), over the six wallpapers, light and dark. The figure is the tile's middle color at its worst wallpaper.
  - Settings today: 1.3 in light, 5.8 in dark. Files: 2.5 and 3.0
  - lightness alone does not explain it: Messages is at 1.4 in light, but its green differs in color. Settings differs in neither: 0.08 in Oklab, where every other tile with a color has 0.19 or more
  - so an option needs a deeper tile, or a color, or a light tile whose sign carries it as the white ones do
  - what limits it: Terminal, just before it in the dock, is graphite; a tile as dark as that is at 1.3 in dark; the folders after it may be sky blue (T1907)
