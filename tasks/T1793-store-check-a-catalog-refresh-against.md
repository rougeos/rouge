---
id: T1793
title: Store — Check a catalog refresh against the newly landed search reader
status: in-progress
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:15Z
parent: T1766
---

## Goal

T1760 landed on main with an extra check when the first Watch has no source mark. Combine it with the source check and shared refresh from T1766 and T1767 in a private copy. Keep the five individual update tests from T1789.

Use the actual Kit reader proposed in OS T1765 and generated replies. Do not enable imports before OS lands.

## Done when

- [ ] Exercise a delayed first Watch, a source replaced before its catalog refresh, one successful or failed refresh across two windows and an unrelated individual app update. Verify the unaffected source, old selections, icons, current build and number of requests.
- [ ] Leave a repeatable comparison with a clean dependency install. Record which saved and live results both readers may use, any regression and the remaining installed checks. No production import, service changes or visual work.

## Log

- 2026-12-26T21:15Z started
