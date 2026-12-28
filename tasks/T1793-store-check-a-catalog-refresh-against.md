---
id: T1793
title: Store — Check a catalog refresh against the newly landed search reader
status: done
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:23Z
parent: T1766
---

## Goal

T1760 landed on main with an extra check when the first Watch has no source mark. Combine it with the source check and shared refresh from T1766 and T1767 in a private copy. Keep the five individual update tests from T1789.

Use the actual Kit reader proposed in OS T1765 and generated replies. Do not enable imports before OS lands.

## Done when

- [x] Exercise a delayed first Watch, a source replaced before its catalog refresh, one successful or failed refresh across two windows and an unrelated individual app update. Verify the unaffected source, old selections, icons, current build and number of requests.
- [x] Leave a repeatable comparison with a clean dependency install. Record which saved and live results both readers may use, any regression and the remaining installed checks. No production import, service changes or visual work.

## Log

- 2026-12-26T21:15Z started
- 2026-12-26T21:15Z All five inputs applied cleanly over 29a9b5617 in a private archive. Used just the T1765 decoder and recorded interface changes from ea024debf, preserving the newer shared Kit validation helpers. T1789 and both catalog patches applied without adaptation. Clean offline install passed the 33-workspace lock check.
- 2026-12-26T21:17Z The original 171 Store, 22 service, nine origin and 17 refresh checks passed. A held reply exposed a separate gap. Both windows read A, lost the first Watch mark and read again. A later-started List identified source B and began Refresh. The earlier List A arrived last and made the old row and icon selectable again. Checking the reader order and a narrow correction.
- 2026-12-26T21:18Z I repeated the four failures with the unmodified Store and Kit sources at 29a9b5617. The old row and icon remained selectable with both orders of replies in the directory and SQLite readers.
  - The comparison mounted two controllers under generated replies. No installed Store window or actual Install was involved.
- 2026-12-26T21:21Z The stale selection also reproduces with unchanged 29a9b5617 Store and Kit. In both reply orders the earlier reading remained usable in the directory and saved reader after the second window saw a replacement. Reversing the request order in the private integration could also cause a second automatic Refresh after failure. A one-file search correction using T1768’s existing shared subscription now withholds contradictory rows and preserves the original pending attempt.
- 2026-12-26T21:22Z Replayed landed, shared and all from fresh archives with offline installs and 33 packages in the lock. Four controls on main and 11 of 15 in the uncorrected integration failed as expected. All 15 passed after the private correction, plus 171 Store, 22 service, nine origin and 17 refresh tests, strict types and nine controller checks.
  - Both readers hid the disputed listing and icon. The failed refresh made one request instead of two. T1798 covers the separate open page and completed Install.
- 2026-12-26T21:23Z All 15 combined checks passed in an isolated correction using T1768’s subscription. Late contradictory replies withdraw only the disputed source until fresh evidence. Both request and reply orders were covered. During a pending Refresh, failure left one attempt instead of two. Success, loss and failure with an unrelated update each used eight Lists, one Watch, one Refresh and no Look or installation.
- 2026-12-26T21:23Z Clean offline comparison passed strict types, nine controller structure checks, 22 Kit cases, 171 Store tests, nine T1766 and 17 T1767 probes. The unchanged reader failed four conflict cases. The private combination failed 11 of 15 before correction. No installed desktop or shipping import was used. Service timing, selection and receipt checks, installed persistence and Linux coverage remain separate.
- 2026-12-26T21:23Z checked: Exercise a delayed first Watch, a source replaced before its catalog refresh, one successful or failed refresh across two windows and an unrelated individual app update. Verify the unaffected source, old selections, icons, current build and number of requests.
- 2026-12-26T21:23Z checked: Leave a repeatable comparison with a clean dependency install. Record which saved and live results both readers may use, any regression and the remaining installed checks. No production import, service changes or visual work.
- 2026-12-26T21:23Z done

## Result

Two windows could disagree about a source and make an old listing selectable again. The private correction withheld disputed results and icons while preserving the other verified catalog. An unrelated app update showed the correct build, and the failed refresh ran once.

All 234 checks passed in a clean offline trial. T1766 will integrate after OS T1765. T1798 covers previously opened pages and completed jobs. No installed service or Store window was used.
