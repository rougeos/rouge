---
id: T1371
title: Task Manager — Reconcile the unit names used for usage totals and app launches
status: in-progress
owner: t1371-unit-names
area: kit
created: 2026-12-24
updated: 2026-12-24T09:49Z
parent: T1369
---

## Goal

In T1369 the published apps.running worker ignored app-shell-org.example.Photos-12.scope with 25 MiB. Beside app-flatpak-org.example.Photos-77.scope with 16 MiB the reported total was 16 MiB. The native helper and compositor accept the shell-prefixed form in their own tests.

Check which names we produce and support before joining the two readings in Task Manager. The evidence was generated. We have no installed example of the shell-prefixed name.

## Done when

- [x] Compare the supported forms for service, scope and escaped app IDs across both readers, with examples. Record deliberate differences and correct any understated totals in Kit. Keep identifiers for showing an app separate from what a desktop action targets.

## Log

- 2026-12-24T09:45Z assigned: t1371-unit-names
- 2026-12-24T09:45Z started
- 2026-12-24T09:46Z Compared the three readers by reading.
  - appOf takes a launcher's name only as flatpak- on a scope; the two Rust readers take any, on scopes and services.
  - appOf wants a numbered scope; the Rust ones take any random part.
  - Id rule and escapes differ from the helper at the edges. appOf will follow the helper.
  - Meant: the compositor wants an ASCII id with a dot, and also reads app slices. An app slice is in no usage total; nothing of ours makes one.
- 2026-12-24T09:49Z apps.running now reads unit names by the helper's rule: ae306985d on kit/t1371-unit-names.
  - The Rust tables' examples are a table in runningApps.test.mjs. Five faults put back one at a time, each seen to fail.
  - Hosted job gh-51558912949 (arm64): 10 tests, 9 passed, 0 failed, 1 skipped (real units: no service manager there). tsc passed.
  - Left: an app's slice is in no total, as the helper lists none. Nothing of ours makes one.
- 2026-12-24T09:49Z checked: Compare the supported forms for service, scope and escaped app IDs across both readers, with examples. Record deliberate differences and correct any understated totals in Kit. Keep identifiers for showing an app separate from what a desktop action targets.
