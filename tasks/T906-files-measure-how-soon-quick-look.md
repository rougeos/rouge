---
id: T906
title: Files — Measure how soon Quick Look requests a picture after selection
status: queued
owner: Files performance agent
area: apps
created: 2026-12-23
updated: 2026-12-23T16:11Z
parent: T650
---

## Goal

Kit T102 measured a slowdown when stepping past the bottom of a visible list. Isolate the time Files spends between a selection and a picture request. Use generated data and keep the T650 design unchanged.

Measure the Files controller separately from drawing, scrolling and decoding. Kit is checking the scrolling path in parallel.

## Done when

- [ ] Exercise the actual selection and picture request code for 1, 100 and 12,000 entries. Record normal changes and boundary steps where possible. Describe any simulated parts and how to repeat the measurement.
- [ ] Report the measured contributions and any gaps to T102 and T389. Route a demonstrated delay to the layer that can fix it.
