---
id: T1472
title: Store — Open only the catalog result that still matches
status: done
owner: Store navigation agent
area: apps
created: 2026-12-24
updated: 2026-12-26T13:21Z
parent: T508
---

## Goal

T1099 and T1470 found that a search can reorder an app under the pointer or keep returning an obsolete row when the reader changes. Provide the nonvisual handoff from the current search to an inventory page. A press on the wrong source must never open another source’s offer.

## Done when

- [x] Confirm that a held action uses the exact published listing among the current matches. Check a later source with the same app ID, changed query, reader or language, disabled or retired inventory and unmount. Retain a valid press across a reorder if the same row is still current.
- [x] Pass only the selected ID and source into the existing inventory contract. Keep Look authoritative for the build. Cover with focused controller checks and verify decisions against the generated replay. Keep visual work, persistence, installs and Back policy separate.

## Log

- 2026-12-24T13:26Z started
- 2026-12-24T13:26Z The Store tree at 2c5582502 is identical to origin/main at d0dbea5d9. I am working on kit/t1472-store-results with the current search and inventory hooks. T1470 supplies the generated reordering and removal cases.
- 2026-12-24T13:29Z The catalog hook now memoizes current matches and checks the pressed object against the last committed results. A read or query change retires the action even when the query text returns.
  - The existing inventory guard now covers search too, so a Reload or Refresh can reject the action before the next render. Testing those transitions with controlled List and Look replies.
- 2026-12-24T13:30Z Strict Store types and 132 appAccess tests passed on the staged tree. Four focused cases cover duplicate IDs, Look choosing a different branch, changed or cleared query, returning to the same words, replacement, unmount and immediate Reload and Refresh.
  - All 18 T1470 scenarios produced identical search, selection and detail traces through the new method. The replay also asserted refusal of obsolete rows in the current results.
- 2026-12-24T13:30Z checked: Confirm that a held action uses the exact published listing among the current matches. Check a later source with the same app ID, changed query, reader or language, disabled or retired inventory and unmount. Retain a valid press across a reorder if the same row is still current.
- 2026-12-24T13:30Z checked: Pass only the selected ID and source into the existing inventory contract. Keep Look authoritative for the build. Cover with focused controller checks and verify decisions against the generated replay. Keep visual work, persistence, installs and Back policy separate.
- 2026-12-24T13:31Z Signed 5ae9009dc on kit/t1472-store-results. A clean archive of the signed revision repeated the strict type check, all 132 focused tests and the 18 generated traces.
  - The local SSH signature integrity check passed. Git has no allowed signers file here. No push, workflow or visual work. The caller keeps navigation and supplies the query.
- 2026-12-24T13:31Z blocked: Ready for Apps review of 5ae9009dc and the combined checks.
- 2026-12-24T13:32Z I checked the hook, inventory guard and all four new tests and verified the signature of 5ae9009dc. Strict types and 132 controller tests passed on its clean archive. The 18 generated scenarios matched exactly.
  - The signed combined change aa125cef1 has the same tree. Pushed kit/t1472-apps requesting both Linux targets in parallel.
- 2026-12-24T13:32Z blocked: Both Linux results and the exact Apps tree on top of T1462 are due for review by 14:12 UTC.
- 2026-12-24T13:34Z GitHub Actions run 51595403193 began at 13:32 UTC on aa125cef1. The Store suite now includes four regressions for source, query, reload and refresh.
- 2026-12-26T12:08Z Read both targets on 51595403193. Each passed 871 app tests with two skips, 65 Files checks and all three 20-row openings. The x86_64 behaviour job failed answering.two. Both windows did not return to the expected state. Treat the run as failed.
- 2026-12-26T12:08Z blocked: T1624 checks the same Store code and the two-window case on current Kit.
- 2026-12-26T13:21Z The 136 Store tests passed on each target in 51946648963, including the four held press regressions. Both two-window checks passed. The landed Apps tree matches the tested one.
- 2026-12-26T13:21Z done

## Result

A held search result opens only its original listing while the query, source and reading still match. Landed in 0fbfabbdb.
