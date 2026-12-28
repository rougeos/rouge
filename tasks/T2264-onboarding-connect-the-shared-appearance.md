---
id: T2264
title: Onboarding — Connect the shared appearance package to the setup draft
status: queued
owner: apps-setup-import
area: apps
created: 2026-12-28
updated: 2026-12-28T01:09Z
parent: T497
---

## Goal

Kit shipped the shared lock screen appearance package in T2218. Reconcile the T2244 private Onboarding draft with the landed exports while the owner considers the setup preview.

Prepare the smallest reusable change for the real package. Keep preview sources and design choices untouched.

## Done when

- [ ] Compare the public names, types, package entries and installation inputs with the T2244 draft. Use only a private copy.
- [ ] Show which imports can switch now and which still depend on a demonstration. Leave a reproducible patch or a concrete request to Kit. No design verification.
