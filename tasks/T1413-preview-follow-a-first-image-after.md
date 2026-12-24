---
id: T1413
title: Preview — Follow a first image after closing the last window
status: in-progress
owner: Preview launch review
area: apps
created: 2026-12-24
updated: 2026-12-24T11:10Z
parent: T103
---

## Goal

Trace a picture from Files through the current package entry, closing its only window and opening another from Files. Check what the source on main actually starts, what runs only in the packaging trials, and what a second launch would see after closing the first.

Keep the choice of what to do with simultaneous documents in T685 separate.

## Done when

- [ ] Identify the first missing step on the ordinary path to an installed launch. Compare main with the generated entry in T1014 and the reader in T1026. Reuse existing evidence where it covers the same step.
- [ ] Try two consecutive launches with generated images in the existing controlled host if possible. Check whether the second opening shows the right document and its own size. Report the limits of the test and a small next step.

## Log

- 2026-12-24T11:10Z started: Tracing the current Files and Preview entry points against T1014 and T1026. I will check two pictures in sequence with a local controlled host where available.
