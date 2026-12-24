---
id: T1464
title: Files — Identify which account metadata changes during viewer delivery
status: queued
owner: Files Open agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:10Z
parent: T644
---

## Goal

T1460 recorded one difference in a disposable account without saving the field. Keep that result. Improve the test observation and isolate whether a similar change happens at rest, during private preference writes or when a chosen test viewer starts.

## Done when

- [ ] Capture itemized differences in generated configuration metadata only. Use a clean control period and compare phases within one fresh disposable guest. Do not inspect contents, change account defaults or change how the installed reader works.
- [ ] Keep the original strict comparison and all original evidence. Record any unexplained difference and only the categories of items on the board. No windows, real data, elevated privileges or network.
