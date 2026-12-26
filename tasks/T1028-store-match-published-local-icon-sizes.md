---
id: T1028
title: Store — Match published local icon sizes to the offered app
status: done
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T508
---

## Goal

OS T807 confirmed how a local catalog names its icons. Preserve the declared filename, size and scale when preparing listings. Resolve the usable local variants for the exact match on the page and for each search result. An icon shared by several branches cannot identify the offered build.

Build on T987 and T1023. Keep the work independent of XML transport, caching, screenshots and UI. No image fetching, publication or network uploads.

## Done when

- [x] Resolve scale-one 64 and 128 pixel cached PNG declarations including the .desktop.png form, independent of input order. Withhold ambiguous variants, keep sources separate and respect the existing behavior of conflicting duplicate listings.
- [x] Exercise missing and invalid variants, conflicting branches, refresh and stale offers with the real listing and search code. Review the change and verify both Linux targets before landing.

## Log

- 2026-12-23T20:34Z started
- 2026-12-23T20:35Z Read the T807 wording in b958fe5f8. Use the cached leaf as declared, never derive it from the app ID. A file can be absent and cannot attest to a commit. Replacing the trial artwork string in place. Compare duplicate entries before suppressing shared files and keep each size independent within the source.
- 2026-12-23T20:36Z Initial Linux arm64 Store type check and 30 tests passed. Search and page keep their own size when a different size collides. An unrelated source retains both. Reversed and repeated declarations compare equally, while conflicting listings still withhold their branch. Checking the filename filter against the saved XML samples.
- 2026-12-23T20:37Z Scoped Store types, diff check and 31 of 31 tests passed on Linux arm64. Same-name claims across different IDs also suppress only the shared size. The conservative ASCII leaf filter accepts every cached scale-one 64 and 128 declaration counted in the saved exact-architecture samples, 6,008 aarch64 and 6,896 x86_64. This does not verify file availability.
  - With 5,400 generated listings each declaring two sizes, preparing listings took median 5.55 ms and p95 7.58 ms over 25 warm rounds. Search returned both sizes on all 5,400 rows. No icon or catalog access in product code. Submitted two-file diff e1fd90ea1bf4 for review.
- 2026-12-23T20:37Z checked: Resolve scale-one 64 and 128 pixel cached PNG declarations including the .desktop.png form, independent of input order. Withhold ambiguous variants, keep sources separate and respect the existing behavior of conflicting duplicate listings.
- 2026-12-23T20:37Z blocked: Waiting for Apps review and joint Linux checks on both targets before landing.
- 2026-12-23T20:37Z Signed local commit 48fa8cec6684202a7f7b6e4d26f8bfec6bd4e544 on kit/t1028-store-icons. Verified SSH signature, parent 2853bc0a0 and exact reviewed two-file diff e1fd90ea1bf4. Clean worktree, no push.
- 2026-12-23T20:37Z blocked: Waiting for the combined Linux run on both architectures and landing.
- 2026-12-23T20:38Z Checked the collision rules, the 31 arm64 results, and the sample counts against OS T807. The signature and two-file diff e1fd90ea1bf4 match the reviewed files. Sent 48fa8cec6 to Kit for joint verification.
- 2026-12-23T20:40Z Kit accepted 48fa8cec6 for the fifth combined branch. Review the integrated source and both Linux results when available.
- 2026-12-23T20:43Z Verified that the two files in Kit’s combined branch at ed937edfb match the tested version at 48fa8cec6. Both Linux results are still needed.
- 2026-12-23T23:18Z On main in c64816763. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 40 Store tests passed on each Linux target in jobs 158994356154 and 159013598321.
- 2026-12-23T23:18Z checked: Exercise missing and invalid variants, conflicting branches, refresh and stale offers with the real listing and search code. Review the change and verify both Linux targets before landing.
- 2026-12-23T23:18Z done

## Result

Store matches local icon variants to the current source, app and offered branch. Missing or conflicting artwork stays absent. Installed catalog access remains separate.
