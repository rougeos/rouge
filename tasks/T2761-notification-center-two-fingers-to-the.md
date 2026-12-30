---
id: T2761
title: Notification Center: two fingers to the right close it from anywhere on the screen
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "Two finger gesture to close notification center should work anywhere on screen."

Today it closes only with the pointer over the column, or from the touchpad's right edge (T2550).

## Done when

- [ ] With Notification Center open, two fingers going right close it wherever the pointer is and wherever they began on the touchpad
- [ ] With it closed, scrolling sideways in an app is as before
- [ ] The owner has tried it on the M1 laptop

## Log

- 2026-12-30T07:27Z started
- 2026-12-30T07:28Z Change on kit/t2761-close-anywhere (b87a1bf48b): with the column in, two fingers right close it, whatever the pointer and where they began. Hosted jobs running on both processors.
- 2026-12-30T09:08Z Read by the coordinator at b87a1bf48b: right, green on arm64 and x86_64, and red with the old rule put back. Goes into Build 81.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
