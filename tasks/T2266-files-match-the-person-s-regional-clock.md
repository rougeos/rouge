---
id: T2266
title: Files — Match the person’s regional clock in the Modified column
status: done
owner: apps-files-dates
area: apps
created: 2026-12-28
updated: 2026-12-28T01:38Z
parent: T117
---

## Goal

The Files list formats Modified from the app language alone. Kit T2209 now separates the language of the words from the region and the clock.

Compare current dates and an earlier year using the public formatters. Preserve how much information the column contains. Keep visual choices open.

## Done when

- [x] Show where the existing column and Kit agree or differ for at least two combinations of language and region. Include a change of year and the clock.
- [x] Prepare a private adaptation for Files, or a minimal example of what Kit still needs to supply. Record which other app call sites need the same change.

## Log

- 2026-12-28T01:17Z started: Tracing Files and Kit date selection, clock settings and year comparison. The Mac reports memory pressure, so starting with the source review.
- 2026-12-28T01:20Z Files fixes its two date formatters at module load using only the app language. Kit can select the clock from the regional settings.
  - The menu bar already gives translators one message for the date and time. Trying that with the real Files callback and synthetic catalogs. Tasks also has a fixed 12-hour clock.
- 2026-12-28T01:21Z Prepared a private Files patch and eight combinations of language and format settings, using Kit’s own message transform.
  - The replay deferred at pressure 2. Reviewing the metadata, calendar boundary and other call sites in the meantime.
- 2026-12-28T01:22Z The private change keeps current-year day and time in one translatable message, and day, month and year for all other years. Files is the only matching formatter under apps/.
  - The Tasks clock, dates and weekdays under kit/apps/tasks/src/format.ts are another migration. Files and Messages prototypes have their own fixed UTC examples.
  - Cached table rows can survive without recomputing their text. Re-evaluating at New Year does not prove a live midnight refresh.
- 2026-12-28T01:22Z checked: Prepare a private adaptation for Files, or a minimal example of what Kit still needs to supply. Record which other app call sites need the same change.
- 2026-12-28T01:23Z The comparison is still deferred at elevated memory pressure. Recorded source expectations separately from any measured results.
  - For English with German formats Kit gives 15 Jan and 16:40. For German with US formats it gives a 12-hour clock. Current Files always keeps the clock of the language.
  - For a file dated 1 January 00:40 UTC in Los Angeles, the local year changes at 08:00 UTC. Both callbacks use the local year to decide when to drop the clock.
- 2026-12-28T01:24Z T2196’s numeric month is expressible with public DateParts. Added its Korean December readings at 10:00, 10:01, 10:04, 22:04 and 22:05 with two clock settings as a separate string comparison.
  - T2196 measured the earlier drawings. This trial cannot establish whether any label fits the column.
- 2026-12-28T01:25Z Prepared the bounded command python3 -I -B -S build/t2266/replay.py with the patch and comparison notes. It deferred again at 01:25 UTC at pressure 2.
  - The call-site measurements remain outstanding. The source comparison and the draft are ready for review.
- 2026-12-28T01:27Z I checked the private patch and the table cache on main. The rows can keep the text unchanged while their identities match. The compact numeric option is available for Korean. I flagged the Tasks clock to Kit.
  - The guarded coordinator comparison also deferred for a minute under memory pressure. No additional swap writes in that interval. Retrying without a build or a window.
- 2026-12-28T01:30Z I ran the isolated comparison with the Apps lock, a 32 MiB V8 old space limit and a check on free memory and swap writes. Pressure was at warning level. Swap writes had been flat for over three minutes and stayed flat across the 0.63 second run. Maximum resident size was 104 MiB.
  - All 48 date pairs, 32 fallback comparisons, translator reordering and ten compact Korean labels passed. English with German formats changed Jan 15, 4:40 PM to 15 Jan 16:40. German with US formats changed 15. Jan., 16:40 to 15. Jan., 4:40 PM.
  - The previous year kept the month, day and year. At local midnight a December file changed from time to year and a January file from year to time on recomputation. Automatic refresh and visual fit still need a design round.
- 2026-12-28T01:30Z checked: Show where the existing column and Kit agree or differ for at least two combinations of language and region. Include a change of year and the clock.
- 2026-12-28T01:30Z done
- 2026-12-28T01:33Z Kit took the Tasks clock follow-up. The planned change uses formatTime with the existing UTC shift. The candidate still used the earlier clock at 66271a527.
- 2026-12-28T01:38Z The planned Tasks change now appears in the Kit integration at 85d801676. The clock passes the shifted time to formatTime in UTC, preserving the intended local hour.

## Result

The private patch uses the regional clock and one translatable message. Across eight combinations the callback kept the year or time as appropriate. Kit also supports the compact numeric month candidate for Korean.
No app or preview changed. The trial used generated translations. A cached row can keep its old label until updated.
