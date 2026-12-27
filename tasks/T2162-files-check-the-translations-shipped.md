---
id: T2162
title: Files — Check the translations shipped beside the app and what a session can select
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T20:33Z
parent: T1924
---

## Goal

T1924 started Files with a language override. OS T1966 installed the desktop. T2089 fetches translations for Flatpaks separately. Check which draft files travel with the built-in app and what it actually shows without a test override.

Keep unreviewed translations out of the declared release list. Use existing build evidence and the pinned sources. Separate the build recipe, an artifact, a simulated session and an installed session.

## Done when

- [x] Identify the pinned app, bundle destination and draft catalogs. Check the available image evidence or name the exact missing check.
- [x] Compare normal German and Korean locale selection with the explicit draft override and English. Explain any gap and tell Kit or OS what still needs checking.

## Log

- 2026-12-27T18:42Z started
- 2026-12-27T18:44Z Desktop 41 pins Files, its launcher and native module to d1042e094. The test and dev recipe copies every catalog JSON beside the bundle.
  - The install step would fail with no catalog at all. It does not require German or Korean individually. Files declares no translated languages. I will compare the pinned reader with local artifacts.
- 2026-12-27T18:45Z OS G8 lists Files dist but does not enter app.locales. Its assertions cover service files, startup, ownership and related metadata. The green run 52138384319 in T1915 does not prove both catalogs.
  - A test or dev image needs a read of de.json and ko.json under /usr/lib/rouge/apps/files/dist/app.locales. T1966 installed desktop 37. T1969 staged both files and exercised an earlier arm64 bundle.
- 2026-12-27T18:45Z checked: Identify the pinned app, bundle destination and draft catalogs. Check the available image evidence or name the exact missing check.
- 2026-12-27T18:47Z Compared the T1969 staged catalogs with the desktop 41 sources. Both contain all 24 Files draft IDs and their texts among 75 messages, with isDeclared false.
  - Read G8 logs for the older desktop 37 image and desktop 42 candidate 52140289011. Both list app.locales beside app.mjs, without the filenames or contents.
- 2026-12-27T18:47Z The actual Kit readers from d1042e094 and c8de522f3 each passed 14 offline checks on copies of the T1969 catalogs. German, Korean and English sessions used English words. KIT_LANG=de and KIT_LANG=ko selected the drafts.
  - A Korean session still chose ko-KR for shaping. A missing Korean catalog gave English even with the override. The reader cached the first choice. These were simulated environments without an installed launch.
- 2026-12-27T18:48Z Apps has asked OS to check the two installed files on desktop 41. The optional read-only Node snippet also checks language, draft flags and three Files keys per catalog. Its staged checks passed.
  - On a fresh ordinary German or Korean sign-in, look for Home and Favorites in English. That observation alone cannot prove delivery. The installed check remains with OS.
- 2026-12-27T18:48Z checked: Compare normal German and Korean locale selection with the explicit draft override and English. Explain any gap and tell Kit or OS what still needs checking.
- 2026-12-27T18:49Z Repeated all 28 cases against the pinned readers. The 24 Files messages in each staged catalog matched. An ordinary German or Korean session still shows English because these are drafts.
  - Asked OS for the two files on the thirteenth image. T1924 keeps the installed check and the translation release decision.
- 2026-12-27T18:49Z done
- 2026-12-27T20:33Z OS confirmed the installed catalogs on image 1.20261227.7006. Files has de.json (2,703 bytes) and ko.json (2,475 bytes) beside the app.
  - This answers the packaging question in the result. T1924 records the distinction from ordinary language selection.

## Result

Verified the pinned recipe and staged German and Korean catalogs. Both readers passed 14 selection and fallback cases each. Normal sessions still use English.
Image logs showed the directory only. The two installed files still need confirmation in T1924.
