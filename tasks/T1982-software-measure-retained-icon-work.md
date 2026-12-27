---
id: T1982
title: Software — Measure retained icon work after changing pages and closing windows
status: queued
owner: Software memory reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T06:35Z
parent: T508
---

## Goal

Revisit the visible icon reader in Software with a changing source, overlapping windows and delayed replies. Earlier trials measured native reads and a catalog exchange (T1033, T1063). Measure how much work and how many decoded images the current controller retains as a person changes views.

Use generated listings and counted stand-ins. Keep the registered design and real catalogs untouched.

## Done when

- [ ] Measure active and obsolete work, peak live images and releases across rapid page changes, a source change and closing one window while another remains open.
- [ ] Recheck a late completion after both windows close. Separate measured controller retention from any estimate of native memory. Record a replay and a targeted remedy if the trial identifies a fault.
