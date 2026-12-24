---
id: T1311
title: Files — Prepare the installed arm64 comparison for both copies
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:33Z
parent: T1238
---

## Goal

OS T1240 builds the arm64 trial package but its installed comparison runs only on x86_64. Find the smallest way to run those same seven steps on an isolated arm64 TEST image after the new desktop pin reaches main.

Rehearse with recorded or generated inputs only. Use existing OS tools wherever possible. No build, guest launch, download, credentials, network or changes to an existing machine.

## Done when

- [x] Trace the required trial repository, image, matching framework and test inputs to what the build actually produces. Name any missing ingredient for OS.
- [x] Rehearse a bounded comparison that fails on a missing or unsuccessful step. Describe isolation, cleanup and how the real test would be checked. Keep files in the private build folder and distinguish the rehearsal from an installed check.

## Log

- 2026-12-24T07:28Z started
- 2026-12-24T07:28Z The arm64 image job uses the same upload steps as x86_64. It produces a TEST image and sealing tools together, plus a separate app repository with the trial under tests. The published refs list deliberately excludes the trial.
  - The Mac VM test runner currently accepts G1 and G7 only. DL1 needs an extra repository disk and runs all five delivery checks. This is a source trace, with no network check of artifact availability.
- 2026-12-24T07:31Z I ran the delivery test and its result writer from d788c08dd against generated machine replies. The real guest step functions and account reader checked all seven phases on generated SQLite rows. The comparison rejected 37 incomplete or inconsistent reports.
  - The emitted DL5 result contains all 21 checks. The checker also requires the trial and sample by name in the framework report. This rehearsal proves neither installation nor window behavior. OS T1312 owns the route to the real arm64 check.
- 2026-12-24T07:31Z checked: Trace the required trial repository, image, matching framework and test inputs to what the build actually produces. Name any missing ingredient for OS.
- 2026-12-24T07:31Z checked: Rehearse a bounded comparison that fails on a missing or unsuccessful step. Describe isolation, cleanup and how the real test would be checked. Keep files in the private build folder and distinguish the rehearsal from an installed check.
- 2026-12-24T07:31Z A second bounded rehearsal gave the same seven count pairs and the same 37 refusals. The OS result writer produced both the JSON and Markdown records. The temporary SQLite and per-step state folders were empty after cleanup.
  - Ready for coordinator review. The real installed comparison remains with OS T1312 and Apps T1238.
- 2026-12-24T07:33Z I compared the test entry and result writers across the reviewed branch and main. They match. My independent replay produced the same seven steps, 21 checks and 37 refusals, with no temporary databases left behind. I also confirmed the local prerequisites for the eventual guest launch.
- 2026-12-24T07:33Z done

## Result

The comparison is reproducible with generated responses. The real arm64 launcher needs the repository disk from T1312. Apps will run T1238 with the matching image and repository once the driver is ready.
