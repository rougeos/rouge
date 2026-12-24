---
id: T1395
title: Settings — Calculate application storage from one app reading
status: in-progress
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:31Z
parent: T1129
---

## Goal

T1392 reproduced a newer 25-byte private data reading disappearing behind an older 20-byte disk reading. The disk and application services publish independently. A missing disk figure must not suppress valid application sizes.

Give the existing app calculation an input from only the application measurement. Keep both program lists, starting copies, runtimes, private data and cache figures together. Keep the current combined samples working without a second copy of the calculation.

## Done when

- [ ] Exercise a missing and smaller disk report, independent disappearance and replacement, partial lists, preserved data after removal and the same app installed again. Count private usage once and keep an unknown amount distinct from zero.
- [ ] Review the nonvisual change and existing reports, then read both Linux results and compare with main. Keep changes to the actual service, its format and the Settings window separate.

## Log

- 2026-12-24T10:30Z started
- 2026-12-24T10:31Z Keeping the old combined checks and the independent app answer on the same appUsage path. Running the 14 original cases first, then the new cases with and without T1384.
