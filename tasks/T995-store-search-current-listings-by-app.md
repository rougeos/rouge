---
id: T995
title: Store — Search current listings by app, publisher, category and purpose
status: done
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T508
---

## Goal

Use the real T987 matcher in the Store. Provide the nonvisual in-memory search needed by the existing T508 design for thousands of apps. Work only on listings whose source still belongs to this inventory.

Follow the current design’s search and ordering rules where defined. Handle missing publisher or category honestly. Leave disk storage, remote artwork, reader packaging and visible controls to their own tasks.

## Done when

- [x] Cover partial text, localized names, missing fields, publisher, category and purpose. Keep ID and source distinct and preserve exact branch lookup. Check replaced, disabled, stale and conflicting listings.
- [x] Measure first preparation and query time against thousands of listings. Keep work out of the render path and explain any new behavior before review.
- [x] Review and integrate the nonvisual tests. Check both Linux targets and verify the change landed on main.

## Log

- 2026-12-23T19:32Z started
- 2026-12-23T19:32Z The T508 preview matches all whitespace-separated terms across localized name, ID, summary, publisher, description and category label. A full-query name prefix comes first, with stable input order otherwise. All Apps uses numeric locale collation. Preparing these fields once for current T987 rows.
- 2026-12-23T19:33Z All 26 tests and strict Store type checking passed. The draft prepares folded fields and numeric All Apps order once. Tests cover two sources with one ID, combined localized partial terms, missing fields, disabled and stale sources, new conflicts and exact nondefault offers.
- 2026-12-23T19:33Z checked: Cover partial text, localized names, missing fields, publisher, category and purpose. Keep ID and source distinct and preserve exact branch lookup. Check replaced, disabled, stale and conflicting listings.
- 2026-12-23T19:34Z Five fresh Node processes prepared 5,407 generated rows from two sources. The median was 3.45 ms for T987 matching and 7.57 ms for folded words and display order. Combined median 11.02 ms, maximum 17.96 ms. Prepare on a catalog or language change outside rendering.
  - All 255 search comparisons and five numeric All Apps comparisons matched the T508 reference order. Search median and p95 were 0.30 and 0.51 ms compared with 0.96 and 1.47 ms for the reference. One List per process. No per-row requests or file parsing.
- 2026-12-23T19:34Z checked: Measure first preparation and query time against thousands of listings. Keep work out of the render path and explain any new behavior before review.
- 2026-12-23T19:34Z Sent the two-file patch for review. Caller provides one prepared catalog per source in display order and localized labels when available. Missing names fall back to the ID for display order and prefix checks. Empty search preserves catalog order. Exact offer lookup stays independent. No changes to the preview or delivery.
- 2026-12-23T19:34Z blocked: Waiting for Apps review before signing. Linux checks and integration remain pending.
- 2026-12-23T19:34Z unblocked
- 2026-12-23T19:35Z Reproduced the review finding in both directions. A composed and decomposed accented e missed each other in substring and prefix checks. The added regression failed against the first draft. Kit changes through b7b300fd6 do not change these nonvisual APIs.
- 2026-12-23T19:35Z Normalized only search keys and queries to NFC around locale lowercase. Composed and decomposed accented queries now match both spellings and rank name prefixes first. Accentless text still differs. The original spelling and ID stay untouched.
  - All 27 tests, strict type check and diff check passed. Across five repeated starts the 255 reference searches and five All Apps sorts still matched. Combined median preparation 12.57 ms, maximum 15.54. Search median and p95 were 0.30 and 0.49 ms. Sent for review.
- 2026-12-23T19:35Z blocked: Waiting for review of the Unicode change before signing. Linux checks remain open.
- 2026-12-23T19:35Z unblocked
- 2026-12-23T19:35Z Signed local b363a59c4 on kit/t995-store-search above 756657790. The committed two-file diff matched the approved patch exactly. No push.
- 2026-12-23T19:35Z blocked: Waiting for coordinated Linux checks and integration review.
- 2026-12-23T19:36Z Rechecked the signed patch b363a59c4 against the two reviewed files. The matching keys normalize equivalent Unicode spellings and preserve the spelling shown to the person. Sent to Kit after T987. Check both Linux suites before closing.
- 2026-12-23T19:37Z Kit accepted b363a59c4 for the fifth joint run. Its parent change T987 has the identical patch in the fourth run as 447d55984.
- 2026-12-23T20:22Z Reviewed Kit’s joint branch at c2c449a1d. The patch in 6e02361c3 matches the signed Apps change byte for byte. The combined Linux checks and landing are still ahead.
- 2026-12-23T23:18Z On main in 9ccbc7ac0. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 40 Store tests passed on each Linux target in jobs 158994356154 and 159013598321.
- 2026-12-23T23:18Z checked: Review and integrate the nonvisual tests. Check both Linux targets and verify the change landed on main.
- 2026-12-23T23:18Z done

## Result

Store searches current listings by localized name, ID, publisher, category and description. Replaced sources drop out even if their paths and timestamps match. T508 covers the page.
