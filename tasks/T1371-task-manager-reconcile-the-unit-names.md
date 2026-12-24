---
id: T1371
title: Task Manager — Reconcile the unit names used for usage totals and app launches
status: in-progress
owner: t1371-unit-names
area: kit
created: 2026-12-24
updated: 2026-12-24T09:45Z
parent: T1369
---

## Goal

In T1369 the published apps.running worker ignored app-shell-org.example.Photos-12.scope with 25 MiB. Beside app-flatpak-org.example.Photos-77.scope with 16 MiB the reported total was 16 MiB. The native helper and compositor accept the shell-prefixed form in their own tests.

Check which names we produce and support before joining the two readings in Task Manager. The evidence was generated. We have no installed example of the shell-prefixed name.

## Done when

- [ ] Compare the supported forms for service, scope and escaped app IDs across both readers, with examples. Record deliberate differences and correct any understated totals in Kit. Keep identifiers for showing an app separate from what a desktop action targets.

## Log

- 2026-12-24T09:45Z assigned: t1371-unit-names
- 2026-12-24T09:45Z started
