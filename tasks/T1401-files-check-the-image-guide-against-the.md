---
id: T1401
title: Files — Check the image guide against the current window store and launcher
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T10:45Z
parent: T118
---

## Goal

The guide describes the second version of the saved window database. The source now opens version four. Check the instructions someone building or testing Files will follow.

Distinguish what ships on the development image, what main supports with a supplied window key and what is still waiting for Kit.

## Done when

- [x] Compare the manifest, build element, generated entries, window behavior and database migrations with the guide. Check the evidence for older windows and a newer database.
- [x] Update stale guidance, keep the limits of selection and window restoration explicit, and check commands and links before landing.

## Log

- 2026-12-24T10:39Z started
- 2026-12-24T10:39Z The guide still names version two. The store upgrades through version four and checks for version four on each write. Comparing the image pins with the current source, including the new desktop entry field.
- 2026-12-24T10:42Z Ran the guide’s offline build and service commands on Linux arm64 without the network. Staged three app files and generated three service files for each of the current image pin, the T1335 pin and main. The two newer desktop entries add X-Rouge-OnBus.
  - All 46 window store tests passed on each tree with the native fixture. Checks include upgrading v1 through v3, a newer version, an interrupted upgrade, saved sizes and a late selection. This did not run a desktop.
- 2026-12-24T10:45Z checked: Compare the manifest, build element, generated entries, window behavior and database migrations with the guide. Check the evidence for older windows and a newer database.
- 2026-12-24T10:45Z Revised the window key, version four migration, bus activation and dialog handoff sections. All guide links resolve. The offline commands are identical to those run against all three revisions. The manual graphical start remains covered separately by the installed tests.
- 2026-12-24T10:45Z checked: Update stale guidance, keep the limits of selection and window restoration explicit, and check commands and links before landing.
- 2026-12-24T10:45Z done

## Result

Published in 0ff6925d3. The guide now covers the window store through version four, the launch fields and the point where the dialog needs Kit.

All three offline builds produced the expected six files and passed 46 window store checks each. No manual desktop launch or new restore capability was part of the change.
