---
id: T1387
title: Store — Withdraw old page artwork when the current offer has no listing
status: done
owner: Store actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T508
---

## Goal

T1382 found that a new offer can report a missing catalog or no matching listing while an earlier description and picture remain available for that branch. Withhold those page details when the offer rules them out.

Keep the independent search results and do not infer a mismatch from a missing field or a localized name. Use the existing service reply.

## Done when

- [x] Compare the service’s reasons for missing fields with a missing entry. Exercise a valid sparse entry and the loss and return of a listing through the page and icon controllers.
- [x] Verify the new and existing Store checks on both Linux targets. Keep catalog reload and service calls unchanged.

## Log

- 2026-12-24T10:22Z started
- 2026-12-24T10:23Z The service supplies one reason on all three fields when a catalog or listing is unavailable. A matching entry without a usable title or publisher can still give not-listed on those two fields and not-given on the version. Kit preserves the distinction. The trial will hide only conflicting page detail and leave the independent search untouched.
- 2026-12-24T10:23Z Both negative controls reproduced the earlier description being returned. The candidate tests for a shared missing reason across all three fields only in the catalog lookup for the open page. It leaves Look, installation eligibility, icon scheduling, search and refresh requests alone.
- 2026-12-24T10:24Z Both new tests passed on the candidate, keeping a sparse entry and its independent search row. The previous image was released once. A canceled image arriving after recovery was also released once without replacing the new image.
  - Strict types and all 120 Store tests passed on the isolated patch. Applied after T1375b and T1385, strict types, 132 Store tests and 17 mounted replay cases passed. Run bash build/t1387/replay. This is a generated local check, with both Linux targets still to come.
  - The service can also report not-listed if its helper failed. Withholding detail makes no claim about installation or removal. A positive lookup still lacks a shared revision with the cached catalog. Name changes alone do not disambiguate it.
- 2026-12-24T10:24Z checked: Compare the service’s reasons for missing fields with a missing entry. Exercise a valid sparse entry and the loss and return of a listing through the page and icon controllers.
- 2026-12-24T10:26Z I checked the missing reasons against the service and both new tests on Linux arm64. The 128 px image was released and a late completion could not replace the restored picture. The small result stayed available. Signed 25eae65bb for Kit.
- 2026-12-24T10:26Z blocked: Waiting for the next Kit build after 1bd7fb761, results on both Linux targets and comparison with main. Settings requires T1379.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified 25eae65bb in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: Verify the new and existing Store checks on both Linux targets. Keep catalog reload and service calls unchanged.
- 2026-12-24T12:37Z done

## Result

The Store withdraws obsolete detail and artwork when a current offer lacks a listing. The search result remains available. Landed in 6f1f9640f.
