---
id: T987
title: Store — Keep the offered build’s own listing when search shows another branch
status: done
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:40Z
parent: T508
---

## Goal

Keep one search result per source and app. When the app page receives an offer, show local text and artwork only for the exact Flatpak bundle from that source.

Build the matching logic in the Store and check it with generated entries and the existing controller. No network reader, cache, install operation or change to the design is needed. T892 and T893 remain open.

## Done when

- [x] Match app ID, source, architecture and branch from the bundle. Check default, stable and byte order for search, a different branch for the offer, conflicting entries and absent details.
- [x] Reproduce the T979 refresh and late answer cases. Verify an old catalog cannot supply details to a new inventory even if the path, time and offer are the same. Measure query cost with thousands of entries.
- [x] Review the nonvisual change and run the Store checks on both Linux architectures before landing. Record the remaining reader and installed checks separately.

## Log

- 2026-12-23T19:14Z started
- 2026-12-23T19:14Z The public controller already exposes the exact source object from each decoded List and the service offer separately from installed access. Binding a prepared catalog to that source object can retire both search and page matches without another inventory or path-based key.
- 2026-12-23T19:16Z The first two-file draft passed all 22 Store tests and strict type checking. The generated cases cover multiple sources, one row per app, default and byte order, a nondefault offer, missing exact rows, a return to the same offer and replacement. The trial withholds conflicting metadata on a branch and avoids promoting another branch in its place.
- 2026-12-23T19:16Z checked: Match app ID, source, architecture and branch from the bundle. Check default, stable and byte order for search, a different branch for the offer, conflicting entries and absent details.
- 2026-12-23T19:16Z The final draft passed all 22 workspace tests, strict Store type checking and the diff check. A previous source could not supply metadata after a new List with identical fields. Automatic reread made List and Access only.
  - On the shared Mac, 30 runs preparing 5,408 generated bundles took 1.35 ms median and 2.39 ms p95. A simple substring filter over 5,407 rows took 0.079 and 0.091 ms across 100 runs. Batches of 1,000 repeated exact lookups took 0.014 and 0.020 ms. The probe saw one List and one selected Look. No parsing, network or drawing was timed.
- 2026-12-23T19:16Z checked: Reproduce the T979 refresh and late answer cases. Verify an old catalog cannot supply details to a new inventory even if the path, time and offer are the same. Measure query cost with thousands of entries.
- 2026-12-23T19:16Z Sent the unsigned patch for review. The reader still needs to capture the source before loading its catalog and discard superseded reads. Real catalog access and the signed Store launch in the sandbox remain separate.
- 2026-12-23T19:16Z blocked: Waiting for Apps review before signing and both Linux checks before landing.
- 2026-12-23T19:17Z unblocked
- 2026-12-23T19:17Z Signed local 756657790 on kit/t987-store-listing above 9dca9d895. The combined diff exactly matches the reviewed two-file patch. No push or workflow.
  - In this trial conflicting duplicates withhold the ambiguous branch without promoting another. Integration, real catalog access and the installed launch remain open.
- 2026-12-23T19:17Z blocked: Waiting for the coordinated Linux run on both targets and integration review.
- 2026-12-23T19:18Z Verified the signature of 756657790, its parent and the two files against the reviewed patch. The source object belongs to one inventory. Refresh retires its entries even for a repeated branch and commit.
  - Sent to Kit for the next joint run. The reader will need to keep the source that started each read. No new package or storage choice.
- 2026-12-23T19:21Z Kit confirmed inclusion in the joint D run with the Files changes. Read the Store checks on both Linux targets before closing.
- 2026-12-23T19:37Z Verified the Files and Store sources in Kit 87ea5bb0b. The Files tree matches 3818613bc and the Store matches 756657790. Kit run 51420238207 is in progress. Check arm64 by 20:12 UTC and both targets by 20:44 UTC.
- 2026-12-23T19:37Z blocked: Waiting for the joint Kit checks and landing. Verify both Linux unit logs before closing.
- 2026-12-23T20:07Z Read arm64 job 158892355876 of 51420238207 at 87ea5bb0b. Store passed 22 of 22 including exact offered branch and conflicting matches. Awaiting x86_64 and landing.
- 2026-12-23T20:09Z Verified that the Files and Store sources on main at 8297f3d5e match 87ea5bb0b in run 51420238207. The arm64 unit log is checked. Waiting for the x86_64 log before closing.
- 2026-12-23T20:40Z unblocked: Rechecked the Apps trees on main at 8297f3d5e against 87ea5bb0b and both Linux unit logs. The affected app checks passed on both targets.
- 2026-12-23T20:40Z On 51420238207 the x86_64 unit job 158915020437 matched arm64 job 158892355876. All 13 navigation, five installed-app controller and 22 Store checks passed on each target. Each ran 436 Apps tests with two additional missing-helper cases skipped because a helper was present.
  - The full workflow failed. Kit owns the macOS PIL import and a separate x86_64 test of starting a second copy of a packaged app. Sent the JSON read error from job 158915020575 to Kit. This is not an installed-app result.
- 2026-12-23T20:40Z checked: Review the nonvisual change and run the Store checks on both Linux architectures before landing. Record the remaining reader and installed checks separately.
- 2026-12-23T20:40Z done

## Result

The Store now selects page details by source, app, architecture and offered branch on main. Refresh discards older results. Both Linux unit logs passed. The catalog reader, installed access and actual artwork remain separate.
