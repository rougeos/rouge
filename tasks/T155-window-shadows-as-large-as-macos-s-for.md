---
id: T155
title: Window shadows: as large as macOS's for the selected window, in dark first
status: in-progress
owner: look agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:55Z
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
- 2026-12-18T06:55Z macOS measured in the test VM (macOS 27.0.1, 1x; a titled AppKit window captured with its shadow as alpha, key and with a second window key; numbers only, the captures stay in the VM). Opacity at 2/4/8/16/24/32/48/64 pt below the window: light key .32 .31 .28 .22 .16 .10 .03 .01 (under 2% at 52 pt), light not key .16 .15 .11 .03 .01 0 (17 pt), dark key .56 .54 .49 .39 .27 .18 .05 .01 (55 pt), dark not key .34 .31 .22 .06 .01 0 (20 pt); sides about 60% of the bottom, top about 20%; a 1 px rim of .95-.98 (dark) and .2-.4 (light). One blurred layer fits each within 0.002 rms: dark key 0 18px 41px /0.73, not key 0 7px 17px /0.49; light key 0 18px 41px /0.42, not key 0 7px 17px /0.24. Ours before T155, same measure on the snapshot: dark key .56 .49 .42 .35 .30 .25 .15 .08 (88 pt), so a little fainter near the window and larger, not smaller, than macOS's; dark not key .36 .29 .25 .17 .11 .05 (41 pt), twice macOS's reach, so the step down from the selected window was weak. Light key reaches 83 pt (macOS 52), light not key .10 .08 .05 (macOS .16 .15 .11), as far off as the dark.
