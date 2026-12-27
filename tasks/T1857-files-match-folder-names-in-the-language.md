---
id: T1857
title: Files — Match folder names in the language used for sorting
status: done
owner: Files search agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:35Z
parent: T658
---

## Goal

T1855 found that Files could sort in Turkish but miss IRIS when a person searched for ırıs. The same letters in composed and decomposed forms could hide one of two files called Café. Files, Open and Save all use folderRows.

Keep the locale of the existing sort for the search comparison and treat canonically equivalent spellings alike. Match the displayed name. Preserve the exact keys, labels, order, selection and unfiltered cache. Keep accents significant. Do not change file names, saved state, interface text or the Settings language policy.

## Done when

- [x] Show the old failures and the fix with explicit Turkish and English collators, two equivalent spellings with distinct keys, an unrelated accent and a display label. Check Files and chooser selection with generated data, including a replacement listing.
- [x] Measure the search cost on a large generated folder and guard the unfiltered path. Report the focused regression and type checks. Prepare a small signed branch for review.
- [x] Review both Linux results from Kit and compare the landed files on main.

## Log

- 2026-12-27T00:04Z started
- 2026-12-27T00:06Z Measured narrow searches on generated 12,000 and 48,000-row lists before editing the app. At 48,000, passing the full tr-TR tag for every conversion took about 67 ms. The explicit language subtag took 17–19 ms. English took about 11 ms.
  - A private retained-key comparison reduced the next search to under 1 ms. Checking its memory cost against simpler alternatives.
- 2026-12-27T00:09Z Both new regression cases failed on the original code. The simple comparison using the sort language and canonical forms passed Files types and all 96 applicable checks.
  - The 48,000-row mixed sample took 14 ms in English and 23 ms in Turkish with that direct comparison, up from about 2.5 ms. Comparing a plain ASCII path before settling the change, without retaining new keys.
- 2026-12-27T00:11Z Coordinator checked the proposed folderRows source 5b8e02cae against full locale conversion. All 576 searches agreed across eight languages and two sort directions. The browser kept both exact keys for the equivalent spellings. An unfiltered order did not inspect the language.
- 2026-12-27T00:12Z The ASCII path matched full-tag lowercase and normalization for 1,456 cases in each of the English and Turkish processes, including ordinary labels and dotted and dotless I.
  - The generated Files selection and mounted Open and Save controllers kept the exact spellings separate. The old Open action did not accept a replacement, a fresh selection chose the other key and Save kept its draft.
- 2026-12-27T00:12Z checked: Show the old failures and the fix with explicit Turkish and English collators, two equivalent spellings with distinct keys, an unrelated accent and a display label. Check Files and chooser selection with generated data, including a replacement listing.
- 2026-12-27T00:12Z Signed dbb5a0e8c on kit/t1857-search. Strict Files types passed. The three focused suites had 96 passes and 9 Linux skips.
  - For 48,000 generated rows the first narrow search took 3.85 ms in English and 5.77 ms in Turkish with the ASCII path, compared with 11.33 and 20.78 ms with the simple normalized comparison. Cold unfiltered reads stayed near 39 and 47 ms.
  - No additional cache. All 24 filtered results, arrays and indexes were collected each round, and dropping the listing released the snapshot and its order. Linux and main review remain.
- 2026-12-27T00:12Z checked: Measure the search cost on a large generated folder and guard the unfiltered path. Report the focused regression and type checks. Prepare a small signed branch for review.
- 2026-12-27T00:13Z I verified the signature on dbb5a0e8c and matched both files to the patch I tested. Both new cases failed on the parent. Strict types and 96 focused checks passed on the draft, with nine Linux skips.
  - Kit has the change for a combined run. The faster comparison needed no additional cache.
- 2026-12-27T00:13Z blocked: Waiting for both Linux results and a comparison with the files landed on main.
- 2026-12-27T00:21Z Kit confirmed dbb5a0e8c for the 35th combined run on both Linux targets.
- 2026-12-27T00:34Z Kit included the Files search change as 619503ac3 in build 35. I compared both the controller and its tests. Both match dbb5a0e8c.
- 2026-12-27T01:31Z Kit: on main (bdbc2b254). Both Linux results: kit run 52034934292 and desktop run 52034945679, green on both processor types.
- 2026-12-27T01:35Z Checked 52034934292 on e8ca7fb54 for arm64 and x86_64. Both search cases passed on each, including equivalent spellings with separate keys and the language of the sort. Each Files run passed 717 cases and skipped the Mac-only fallback.
  - The Files tree matches bdbc2b254 on main. Both changed files match the reviewed dbb5a0e8c.
- 2026-12-27T01:35Z checked: Review both Linux results from Kit and compare the landed files on main.
- 2026-12-27T01:35Z done

## Result

Landed in 7f6458359. Files, Open and Save use the language of the sort in search and match equivalent spellings without merging the selection keys. Both Linux architectures passed.
