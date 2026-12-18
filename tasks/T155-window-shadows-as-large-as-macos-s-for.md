---
id: T155
title: Window shadows: as large as macOS's for the selected window, in dark first
status: in-progress
owner: look agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:45Z
---

## Goal

The owner, 2026-12-18, after seeing the dark shadows of T142: "The new dark mode shadows are better, but the ones on windows are too small. MacOS windows have much bigger shadows when selected. I'm sure you can find the actual values for the different states. No need to match macOS 100%, but the general feel should be similar."

## Done when

- [ ] macOS's window shadow measured, not guessed: for the selected (key) and the unselected window, in the light and the dark appearance, its extent on each side, its downward offset and its darkness by distance from the edge, as numbers; ours today beside them
- [ ] The window shadow tokens (selected and unselected) in dark give the same general feel as macOS's: about as large, about as dark, with the same clear difference between the selected window and the others; in numbers beside macOS's
- [ ] The other elevations (menus, popovers, tooltips, cards) are not changed; the light window shadow is changed only if the owner says so (shown as a proposal if it is as far from macOS's as the dark one was)
- [ ] A canvas entry shows a selected window over an unselected one, before and after, light and dark, on a plain ground and a wallpaper; the cost of the larger shadow per frame stated for the software and the GPU painter
- [ ] kit/design/tokens.md updated; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer by the coordinator

## Log

- 2026-12-18T06:45Z started
