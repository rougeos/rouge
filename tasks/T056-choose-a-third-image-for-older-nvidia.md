---
id: T056
title: Choose: a third image for older Nvidia cards?
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T02:24Z
---

## Goal

There will be two images for PCs: a base image and an Nvidia image (D142). The Nvidia image uses Nvidia's current driver, which supports cards from the GTX 16 and RTX 20 series onward.

Older cards (GTX 900 and 1000 series) need Nvidia's older, fully closed driver (the 580 series), which would mean a third image to build, test and publish with every release.

Without it, those cards run on the open-source driver, with less performance and weaker power management. Detail: specs/28-hardware-profiles.md section 4.

## Choice

Do we build a third PC image for older Nvidia cards (GTX 900 and 1000 series)?

1. Not for now; revisit if users ask
2. Yes, plan it with the Nvidia product image

Lean: 1

## Answer

- 2026-12-17T02:20Z option 1: Not for now; revisit if users ask

## Log

- 2026-12-17T02:16Z asked: Do we build a third PC image for older Nvidia cards (GTX 900 and 1000 series)? (1: Not for now; revisit if users ask; 2: Yes, plan it with the Nvidia product image)
- 2026-12-17T02:20Z answered: option 1 (Not for now; revisit if users ask)
- 2026-12-17T02:24Z done

## Result

No third image for now; older Nvidia cards run on the open-source driver. Recorded as decision D160.
