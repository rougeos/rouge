---
id: T831
title: Settings — Distinguish incomplete storage readings and account overrides
status: done
owner: Settings storage agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:37Z
parent: T802
---

## Goal

Use the coverage and program locations agreed with OS in T803. A partial list of apps must never look like an empty inventory. An account copy and an image copy can share an app ID.

Prepare generated examples using the T813 accounting and T817 List reader. Keep the service fields open until OS proposes them. No changes to the design or account access policy.

## Done when

- [x] Exercise measured zero, partial and unavailable categories, retained data, an account override and unmatched bytes. Withhold unsupported totals without losing measured categories.
- [x] Compare the examples with the T803 proposal. Agree on which copy starts and how account and image usage stay separate. Pass any missing cases back to OS before connecting live readings.

## Log

- 2026-12-23T13:27Z started: Checking T803 coverage and the two program locations with an isolated generated fixture. Using T817’s List reader and T813 unchanged. Service field names and access choices remain open.
- 2026-12-23T13:29Z The first nine generated boundary checks passed. T817 confirmed that a 40-byte account copy starts ahead of a 90-byte image copy even when neither is running. The complete account and image program estimates remain separate. A partial image reading leaves the account estimate intact and vice versa.
  - A negative control passed only the 25 retained bytes when the program list was partial. T813 then reported 0 program bytes because the private total happened to match. The boundary must carry completeness independently and omit that total even when all measured private rows reconcile.
- 2026-12-23T13:30Z All 10 cases passed in build/t831-coverage with the unchanged T813 calculation at edd4e9393 and T817 List reader at ec81df9d1. The fixture labels coverage for each category independently. These labels do not specify service fields.
  - In a generated 500-byte account with 200 free, 120 for personal files and 70 for app data, the remainder is 110. If the file count is partial the bar still shows 70, 230 unattributed and 200 free. An absent account reading does not invalidate independent program or runtime estimates.
  - The 70 bytes include 30 installed private, 25 retained and 15 explicitly unmatched. Do not add unmatched twice or infer it from a gap. T803 should say which parent total includes it and distinguish allocated bytes from installed-size estimates.
  - Two copies of one ID need distinct locations and one starting copy. Repeated IDs at the same location or conflicting start information cannot establish that match. T813 lacks per-copy and coverage metadata. Keep both outside its aggregate until the caller can prove the grouping. T817 reports the active Flatpak only.
  - A shared estimate larger than disk capacity can reflect repeated blocks. It did not change account free space, app totals or cache savings. Unmeasured history and Trash stayed absent. No service access or tracked edits.
- 2026-12-23T13:30Z checked: Exercise measured zero, partial and unavailable categories, retained data, an account override and unmatched bytes. Withhold unsupported totals without losing measured categories.
- 2026-12-23T13:30Z blocked: Generated examples are with Apps for the T803 discussion. The service fields, handling of inactive copies and scope of unmatched measurements still need confirmation.
- 2026-12-23T13:31Z Read all ten generated cases and sent the examples to OS for T803. The service proposal needs to distinguish unmatched usage already included in a total and make it possible to detect ambiguous copies.
- 2026-12-23T13:33Z OS specified how T803 will group measurements. Program size belongs to the location and full Flatpak reference. Private data belongs to the app ID once. Unmatched bytes are part of the category total. The service may give only a total if it cannot split the category.
  - When the program inventory is incomplete, data with no matching entry stays unmatched and the retained total is unknown. Asked for a comparison against these rules.
- 2026-12-23T13:34Z unblocked: Comparing the 13:32 T803 clarifications with coverage, full references, retained and unmatched examples in the same isolated trial.
- 2026-12-23T13:35Z Compared T803’s 13:32 rules in 16 generated checks. All passed with the two original source files unchanged. The original ten cases and the expanded version remain separate in build/t831-coverage.
  - Three account references for one ID produced separate 40, 46 and 44 byte estimates. The image copy had 90. Private data was 30 once, never 120. Switching between two same-size branches produced identical T817 List answers. Only T803 can identify the starting full reference. A repeated location and reference goes to unmatched without a per-copy total.
  - The 70-byte data example split into 30 active, 25 retained and 15 unmatched. With a partial inventory still showing the active copy, the split is 30 confirmed, retained unknown and 40 unmatched. An empty partial inventory leaves all 70 unmatched. A measured unsplit total with a reason remains available.
  - Concrete disagreement with the old T813 model. With a 40-byte installed estimate and 55 allocated bytes it computes 95 as appTotals.total. Its app row computes 70 for 40 estimated plus 30 allocated. Neither mixed result fits T803. Keep the measured components apart when connecting Settings. The trial did not change the design or choose service fields.
- 2026-12-23T13:35Z checked: Compare the examples with the T803 proposal. Agree on which copy starts and how account and image usage stay separate. Pass any missing cases back to OS before connecting live readings.
- 2026-12-23T13:35Z blocked: Comparison complete for the agreed T803 rules. Waiting for Apps review before adapting the live calculation. No live readings.
- 2026-12-23T13:36Z Reviewed the 16-case comparison. Sent the need for the starting full reference and location to OS. T813 now owns the correction to the app calculation and T802 has the matching design update.
- 2026-12-23T13:37Z done

## Result

Recorded the T803 proposal in 662e097b8. All 16 generated cases passed, including unequal coverage, two program locations and unmatched data. The trial exposed an incorrect combined figure in the older Settings calculation.

T813 covers the corrected calculation. T803 still owns the live measurements and service interface.
