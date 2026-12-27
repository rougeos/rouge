---
id: T2162
title: Files — Check the translations shipped beside the app and what a session can select
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T18:44Z
parent: T1924
---

## Goal

T1924 started Files with a language override. OS T1966 installed the desktop. T2089 fetches translations for Flatpaks separately. Check which draft files travel with the built-in app and what it actually shows without a test override.

Keep unreviewed translations out of the declared release list. Use existing build evidence and the pinned sources. Separate the build recipe, an artifact, a simulated session and an installed session.

## Done when

- [ ] Identify the pinned app, bundle destination and draft catalogs. Check the available image evidence or name the exact missing check.
- [ ] Compare normal German and Korean locale selection with the explicit draft override and English. Explain any gap and tell Kit or OS what still needs checking.

## Log

- 2026-12-27T18:42Z started
- 2026-12-27T18:44Z Desktop 41 pins Files, its launcher and native module to d1042e094. The test and dev recipe copies every catalog JSON beside the bundle.
  - The install step would fail with no catalog at all. It does not require German or Korean individually. Files declares no translated languages. I will compare the pinned reader with local artifacts.
