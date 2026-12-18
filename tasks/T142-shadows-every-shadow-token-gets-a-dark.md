---
id: T142
title: Shadows: every shadow token gets a dark-mode value
status: in-progress
owner: look agent
area: kit
created: 2026-12-18
updated: 2026-12-18T05:10Z
parent: T127
---

## Goal

The owner, 2026-12-18: "For the request I had to strengthen the window shadow in dark mode, we might need to strengthen the base token we use, since that shadow is just pretty much invisible in dark mode. Actually: all the shadow tokens need adjusting in dark mode." So the fix is at the tokens, for every elevation (controls, popovers and menus, tooltips, dialogs and sheets, windows), not in the window alone: on a dark ground a shadow of the light appearance's strength does not show, so each token gets a dark value of its own.

## Done when

- [ ] Every shadow token has a dark value, chosen by looking and by measurement (the edge of the raised surface against a dark ground behind it, in numbers) and with macOS's dark appearance as the reference for how a raised surface is told from what is under it; the light values unchanged
- [ ] The window's shadow in dark mode comes from its token, not from a special case; whatever T127 added for the window alone is folded into the tokens
- [ ] A canvas entry shows every elevation, before and after, light and dark, on a plain dark ground, a wallpaper and over another window; pictures viewed by the coordinator
- [ ] kit/design/tokens.md updated; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T05:10Z started
