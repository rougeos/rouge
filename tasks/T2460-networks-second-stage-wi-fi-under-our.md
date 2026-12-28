---
id: T2460
title: Networks: second stage, Wi-Fi under our own manager
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T20:14Z
parent: T1901
---

## Goal

The second stage of our own network manager (D411, D461, specs/42-networks.md). The first is the cable, T2345.

It starts when the cable's stage is on `main` and has run on a real computer. Until then nothing of it is built.

After it, NetworkManager may leave the image.

## Done when

- [ ] Wi-Fi as it is today, with the ten rules of the design, passes its rows on an image
- [ ] Only the first network adds further routes and name endings (D472), shown with two networks at once
- [ ] The way back to NetworkManager works from the running system and is tested
- [ ] Both outside readers have read what runs with a right over the network
- [ ] Our manager is not switched on by default in any image before all of these are true
