---
id: T2830
title: A PDF's first page is drawn once, not twice, as it opens
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T00:36Z
---

## Goal

Opening a PDF draws its first page twice: once for the first picture, and once more for the column of pages. Both pictures have the same size.

Measured by the apps coordinator on x86_64 with a scanned page (8.76 MB, 600 × 450 pt), median of three reads: the first drawing takes 239 ms and the second another 220 ms; at twice the scale 256 ms and 237 ms.

It is work done twice, not a wait that a person sees: the first page is on screen already. The column of pages takes the picture that is there.

## Done when

- [ ] Opening a PDF draws its first page once, seen by counting the draws
- [ ] The first picture is on screen no later than today, measured on both processors
- [ ] The picture's memory is given back when the document closes

## Log

- 2026-12-31T00:36Z The same on arm64 (a hosted machine, not the M1), measured by the apps coordinator: the second drawing takes 245 ms, and 263 ms at twice the scale, median of three.
