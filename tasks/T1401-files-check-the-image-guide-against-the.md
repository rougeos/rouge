---
id: T1401
title: Files — Check the image guide against the current window store and launcher
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T10:42Z
parent: T118
---

## Goal

The guide describes the second version of the saved window database. The source now opens version four. Check the instructions someone building or testing Files will follow.

Distinguish what ships on the development image, what main supports with a supplied window key and what is still waiting for Kit.

## Done when

- [ ] Compare the manifest, build element, generated entries, window behavior and database migrations with the guide. Check the evidence for older windows and a newer database.
- [ ] Update stale guidance, keep the limits of selection and window restoration explicit, and check commands and links before landing.

## Log

- 2026-12-24T10:39Z started
- 2026-12-24T10:39Z The guide still names version two. The store upgrades through version four and checks for version four on each write. Comparing the image pins with the current source, including the new desktop entry field.
- 2026-12-24T10:42Z Ran the guide’s offline build and service commands on Linux arm64 without the network. Staged three app files and generated three service files for each of the current image pin, the T1335 pin and main. The two newer desktop entries add X-Rouge-OnBus.
  - All 46 window store tests passed on each tree with the native fixture. Checks include upgrading v1 through v3, a newer version, an interrupted upgrade, saved sizes and a late selection. This did not run a desktop.
