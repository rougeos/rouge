---
id: T1371
title: Task Manager — Reconcile the unit names used for usage totals and app launches
status: done
owner: t1371-unit-names
area: kit
created: 2026-12-24
updated: 2026-12-24T18:27Z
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
- 2026-12-24T10:09Z Apps is replaying the original T1369 generated scope examples on the joint Kit copy. Compare the corrected aggregates with the 24 other launch and activity observations.
- 2026-12-24T10:09Z Apps reran the mounted T1369 comparison twice at 1bd7fb761. A 25 MiB shell-prefixed scope now appears alone, and beside the 16 MiB Flatpak scope yields 41 MiB instead of 16.
  - Replacing the first launch at equal memory left the total at 41 MiB without another notification. That is the expected third difference. The other 23 observations were unchanged. Generated examples only.
- 2026-12-24T18:27Z done

## Result

On main in 686f5e4b3: the framework's totals count an app whose unit carries its launcher's name, by the same rule as the helper; kit run 51562471688 and desktop run 51562476324, both processors and macOS, and kit run 51640088752 on the tree that landed, read job by job. Apps has confirmed it on the joint tree.
Not tried against a real service manager with such units: the check uses a stand-in.
