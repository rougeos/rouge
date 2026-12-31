# Apps review, 27 December 2026

This review follows T717 and T718. The [Apps plan](apps-plan.md) tracks the work. The observations below cover the five app packages on main at `996bfa20d`, the incoming changes in Kit build 42 and 21 active design previews.

## Where changes waited

In [T2111](../tasks/T2111-apps-weekly-performance-review-build.md) seven of eight initial changes spent longer waiting for the eventual successful run to start than in that run. The table uses the first handoff recorded in Tasks, the first matching patch in the group, the first planning job log of the successful run and the local commit on main. Times are cumulative minutes from handoff, rounded to the nearest minute.

| Kit group | Apps tasks in order | First grouped commit | Start of successful run | On main |
| --- | --- | ---: | ---: | ---: |
| 37 | T1920, T1932 | 93, 71 | 137, 115 | 165, 143 |
| 38 | T1968, T1969 | 7, 5 | 40, 38 | 76, 74 |
| 39 | T1986 | 15 | 52 | 79 |
| 40 | T2015 | 1 | 43 | 92 |
| 41 | T2019, T2025 | 65, 22 | 237, 194 | 272, 229 |
| **Median** | **8 changes** | **18** | **83** | **117** |

Several changes shared the same wait. Including T1978, a diagnostic that joined group 38 on its second attempt, brings the medians to 15, 52 and 92 minutes. The five final runs took 26 to 47 minutes, with a median of 28. The final commit preceded the first planning log by 8 to 10 seconds, including dispatch. Only group 40 had a separate creation timestamp. Its plan started three seconds after creation. T717 measured a different queue.

**First priority.** Catch missing inputs earlier. Group 38 lacked a test player and 33 minutes elapsed between attempts. A repeated x86_64 job extended group 40 by 21 minutes. Assembly and corrections overlapped, so the time an earlier check could save is unknown. Kit added a check for the missing player in `c9bc39ab2`. The Programs test passed, including a simulated omission from all three lists. T2114 covers a separate failure the fast workspace check missed.

## What people wait for

1. **Opening Files (T2117).** T2003 recorded the four expected row keys on the first confirmed frame in all 16 hosted Linux arm64 openings. With the CPU renderer requested, median time was 108 ms for a new process and 27 ms for a retained one. The median paired difference was 82 ms. The installed benchmark stops at a presentation callback without identifying rows. Repeat on an installed image with small and 12,000-entry generated folders. Keep the first frame, the first correct listing and the renderer in the record. A correct key alone cannot establish which icon was drawn.
2. **Refreshing Software (T2116).** In three T2106 trials a replacement of 3,429 generated listings reached two headless readers in a median 22 ms. Narrowing a search immediately afterwards took 1.22 ms. These timings exclude the service and drawing. T2066 saved 7 to 9 ms by writing only three changed rows in a separate trial. Reordering much of the list reduced the gain to about 1 ms or less. Compare both approaches with both readers active and a search entered during the update.

## Where the code belongs

[T2112](../tasks/T2112-apps-weekly-organization-review-current.md) checked Files, Preview, Software, Settings and Task Manager. All five packages have test scripts. T722 centralized typed and stored filenames. Files and Preview share Kit picture types and have different requirements for releasing a page and retaining a thumbnail.

1. **Files icons (T2115).** When two filenames look alike, Files adds a distinguishing suffix to a label. On main and the proposed List, that suffix made six document and archive extensions lose their icons. Four image extensions kept theirs. Classify by the stored name after build 42. Six previews touch the table. Keep each design change separate and check paired names, selection and thumbnail eligibility.
2. **Packaging (T2114).** The fast check accepted 34 packages with either the Cosmos or Onboarding sample added. The image resolver refused the missing manifest in each case. Notes with its manifest and two lock entries passed both checks with 35 packages. Add manifests and lock entries when integrating each selected design. In build 42 the Software reader lock was missing from the notices list. Kit's staged fix `2d1012ca0` brings coverage to 34 of 34 lock files. Verify the full notices check at landing.
3. **Software import (T2069).** The index test fixture currently writes the listings. Put the schema, key and complete replacement transaction together when wiring the importer. Exercise that writer from the test with other sources, cancellation, rollback and restart.
4. **Test maintenance.** Document the direct npm suites separately from Settings provider checks, the native Software reader and installed tests. Before moving Kit's running-apps source, replace Task Manager's private test import with a public testing fixture and run both suites. After the importer work, compare Software's three test modules individually and together before sharing their repeated bundle setup.
