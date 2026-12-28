---
id: T1909
title: Files — Measure how apps use hidden Home folders before choosing persistence
status: done
owner: Apps compatibility agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:11Z
parent: T1082
---

## Goal

The owner wants to start with refused writes to the temporary Home. Measure which published apps request hidden paths or persistence, and suggest a small follow-up trial that could change that choice.

Use the existing two architecture snapshots. Count distinct apps, identify overlapping groups and compare with the earlier T1071 estimate. Keep observed startup or save failures separate from permission requests.

## Done when

- [x] Give a reproducible count for each architecture and a deduplicated comparison, including requested writes to hidden paths, persistence and broad access. Explain what the metadata cannot tell us.
- [x] Compare with T1071 and suggest a few applications that would distinguish refusal from a private Home. Give the coordinator a replay without changing system policy.

## Log

- 2026-12-27T02:06Z started: Comparing the two December 20 metadata snapshots with T1071. Keeping requests separate from observed effects on startup and saving.
- 2026-12-27T02:07Z Both snapshots cover 4,224 distinct app IDs. All 3,633 aarch64 IDs also occur on x86_64. I reproduced 976 broad write requests and 17 whole-Home persistence requests. Checking why the older 204 differs.
- 2026-12-27T02:09Z Both snapshots together have 199 IDs requesting writable ~/. paths and 58 requesting named xdg-config paths. Eleven request both. Of those 246, 26 request broad writes too, leaving 220. Excluding broad read-only as well leaves 208.
  - There are 352 persistence declarations by ID, including 17 for the whole stand-in Home. Thirty of the 220 also ask for persistence. A declared path does not establish where the app saves.
- 2026-12-27T02:10Z A second parser agreed on every primary category for all 7,857 records. The aarch64 counts are 146 hidden writes, 53 named xdg-config writes, eight in both, 810 broad writes and 263 persistence requests.
  - Both architectures together have 98 direct ~/.name write requests outside .config, .local, .cache and .var. Of those, 82 request neither broad writes nor persistence. An entry may name a shared path or a file.
- 2026-12-27T02:10Z checked: Give a reproducible count for each architecture and a deduplicated comparison, including requested writes to hidden paths, persistence and broad access. Explain what the metadata cannot tell us.
- 2026-12-27T02:10Z T1071’s 204 could not be reproduced from the stated filter. Excluding broad writes gives 220. Excluding all broad access gives 208. The four prior problem apps all request host, so neither subset includes them.
  - Suggested five new cases on both architectures with GIMP and gedit as controls. Pair refusal and private Home using generated data and compare startup, changed settings and saved bytes after relaunch.
  - Replay from the root with python3 -B build/t1909/count.py and python3 -B build/t1909/verify.py. The README gives filters, limitations and trial steps. No app launched or policy changed.
- 2026-12-27T02:10Z checked: Compare with T1071 and suggest a few applications that would distinguish refusal from a private Home. Give the coordinator a replay without changing system policy.
- 2026-12-27T02:11Z I independently counted both snapshots, treating an empty persistence list as empty. Of 98 direct hidden entries outside the four shared names, 82 request neither broad writes nor persistence. I sent OS the count and trial candidates.
- 2026-12-27T02:11Z done

## Result

Across 4,224 distinct IDs, 199 request writes to a hidden Home path. Including named xdg-config paths and excluding broad writes gives 220. T1071’s 204 was not reproducible. These counts cannot predict failures. All four prior problem apps request host. OS T1910 measures actual behavior.
