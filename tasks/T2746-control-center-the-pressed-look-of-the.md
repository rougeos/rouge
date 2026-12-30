---
id: T2746
title: Control Center: the pressed look of the Wi-Fi tile's arrow
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "Pressed state for the Wifi 'arrow' button in control center is not correct."

## Done when

- [ ] The arrow's pressed look is right on the Wi-Fi tile and every other tile that has one, light and dark, on and off
- [ ] The owner has seen it

## Log

- 2026-12-30T07:18Z started
- 2026-12-30T07:20Z Built on kit/t2745-pressed. Cause: the tile's clear 1.5 pt edge stayed round the arrow's pressed fill, a rim of the tile's color that thinned into the corners; on the accent the fill was so dark that the tile's ink was hard to read. Now the fill reaches the tile's edge and follows its corner, and on the accent it is a lighter shade (the toggle beside it too). One component, so every tile with an arrow. Canvas entry "Control Center: a tile's arrow held pressed (T2746)".
- 2026-12-30T11:39Z Pictures of the Wi-Fi tile's arrow before and after, on and off, light and dark. Other tiles with an arrow are the same component; they were not pictured one by one.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
