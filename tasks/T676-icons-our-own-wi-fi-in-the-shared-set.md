---
id: T676
title: Icons: our own Wi-Fi in the shared set, with its signal levels
status: in-progress
owner: t430-menubar
area: kit
created: 2026-12-23
updated: 2026-12-23T07:27Z
waiting: the owner
preview: canvas kit/t676-wifi-icon: Wi-Fi icon
---

## Goal

The owner, 2026-12-23: "For the menu bar project we made a new wifi icon. Let's make this a Lucide override so that it is what we use everywhere for Wifi (and also make variants with fewer bars lit up for lower signal indicators)."

The drawing is the one the owner approved in the menu bar's round (T430): a wedge and two bands, solid. It lives in the bar's canvas file only; every other place still shows Lucide's.

Split from T619, which keeps the battery and sound glyphs and the bar's clock.

## Thread

- 2026-12-23T07:27Z agent, iteration 1: Our Wi-Fi as one icon, with its weaker signals and Off
  - Full is the icon you approved for the menu bar, unchanged. Good, Weak and None are the same drawing with fewer bars lit; Off has the slash.
  - Look at them at 16, 20 and 32 pt, on the menu bar's black, on a window, on a selected row and in a list of networks. The switch at the top sets how strong the unlit bars are: 20, 30 or 40%.
  - your turn: are these right, with the unlit bars at 30%?

## Done when

- [ ] wifi in the icon set is the approved drawing, unchanged, and every place that shows a Wi-Fi icon shows it with no change of its own
- [ ] wifi-high, wifi-low and wifi-zero are the same drawing with two, one and no bars lit, the others faint; wifi-off matches them; the owner has seen them in the canvas
- [ ] The copies in the bar's file and in the prototypes are gone; checked on both processors; the entry in changes.md; landed

## Log

- 2026-12-23T07:20Z started
- 2026-12-23T07:20Z Started on kit/t676-wifi-icon, from main at 1f2c309d4.
- 2026-12-23T07:27Z preview: canvas kit/t676-wifi-icon: Wi-Fi icon
- 2026-12-23T07:27Z First drawings pushed (f94cd14f5, [skip ci]), for the owner to see in the canvas entry "Wi-Fi icon".
  - wifi is the approved drawing: the same path commands as in the menu bar's file, no number off by more than 0.0002 units (the set writes three decimals). The bar's entry with Wi-Fi shown, rendered before and after at scales 1 and 2, light and dark: not one pixel differs.
  - wifi-high, wifi-low and wifi-zero are the same shapes with the bars that are not lit in a faint layer, a new optional path in an icon's data.
  - wifi-off has the set's slash with a gap above it only: with a gap on both sides, three loose dots were left under it at 16 pt.
  - Drawn by a script (kit/design/icons/solid/wifi.mjs), then the set's generator. The menu bar's copy is removed.
  - Checked: the type check; the entry's pictures at scales 1 and 2, looked at. Not done yet: the renderer's side.
