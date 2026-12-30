---
id: T2748
title: Menu bar: the Wi-Fi and Bluetooth menus have a least width
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "Bluetooth menu (from menu bar icon) should have a min width. Same for wifi."

The library's menu takes its width from its rows and has no way yet to be given a least one.

## Done when

- [ ] Both menus keep one least width, empty, searching or with one short name, from the bar and from the Control Center, and do not change width as names come and go
- [ ] The owner has seen it

## Log

- 2026-12-30T07:23Z started
- 2026-12-30T07:23Z Built on kit/t2745-pressed: Menu takes minWidth (its first list only); Wi-Fi's and Bluetooth's menus take 280 pt, under the bar and under their tiles. Sound's and the battery's are left as they were.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
