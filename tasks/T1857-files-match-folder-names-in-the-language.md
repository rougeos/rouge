---
id: T1857
title: Files — Match folder names in the language used for sorting
status: in-progress
owner: Files search agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:06Z
parent: T658
---

## Goal

T1855 found that Files could sort in Turkish but miss IRIS when a person searched for ırıs. The same letters in composed and decomposed forms could hide one of two files called Café. Files, Open and Save all use folderRows.

Keep the locale of the existing sort for the search comparison and treat canonically equivalent spellings alike. Match the displayed name. Preserve the exact keys, labels, order, selection and unfiltered cache. Keep accents significant. Do not change file names, saved state, interface text or the Settings language policy.

## Done when

- [ ] Show the old failures and the fix with explicit Turkish and English collators, two equivalent spellings with distinct keys, an unrelated accent and a display label. Check Files and chooser selection with generated data, including a replacement listing.
- [ ] Measure the search cost on a large generated folder and guard the unfiltered path. Report the focused regression and type checks. Prepare a small signed branch for review.
- [ ] Review both Linux results from Kit and compare the landed files on main.

## Log

- 2026-12-27T00:04Z started
- 2026-12-27T00:06Z Measured narrow searches on generated 12,000 and 48,000-row lists before editing the app. At 48,000, passing the full tr-TR tag for every conversion took about 67 ms. The explicit language subtag took 17–19 ms. English took about 11 ms.
  - A private retained-key comparison reduced the next search to under 1 ms. Checking its memory cost against simpler alternatives.
