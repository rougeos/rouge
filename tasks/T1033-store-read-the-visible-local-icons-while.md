---
id: T1033
title: Store — Read the visible local icons while search results change
status: queued
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:43Z
parent: T508
---

## Goal

T1028 can match a published PNG to an offer. T1023 timed reading the bytes but left out the image decoder. Check how quickly the Store can actually show the first page and how much work continues after a search or source change.

Use generated local data and existing Kit picture APIs. Keep delivery, persistent caching and the visual design separate.

## Done when

- [ ] Exercise the actual T1028 lookup and a real Linux PNG decode, including a fallback size, a contested name, a missing file and a changed source. Check that a late reply cannot put an icon on the wrong result.
- [ ] Measure first and last icon for 24 visible results, resource use and cancellation during rapid result changes. Separate direct helper cost from any simulated or hosted sandbox work. Record which Kit or OS work is still needed.
