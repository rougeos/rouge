---
id: T1464
title: Files — Identify which account metadata changes during viewer delivery
status: done
owner: Files Open agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:18Z
parent: T644
---

## Goal

T1460 recorded one difference in a disposable account without saving the field. Keep that result. Improve the test observation and isolate whether a similar change happens at rest, during private preference writes or when a chosen test viewer starts.

## Done when

- [x] Capture itemized differences in generated configuration metadata only. Use a clean control period and compare phases within one fresh disposable guest. Do not inspect contents, change account defaults or change how the installed reader works.
- [x] Keep the original strict comparison and all original evidence. Record any unexplained difference and only the categories of items on the board. No windows, real data, elevated privileges or network.

## Log

- 2026-12-24T13:14Z started
- 2026-12-24T13:15Z I will keep T1460 frozen and run a separate diagnostic with a quiet control before any private fixture, a read without a write, an isolated choice, one generated text document delivered to the test handler, and restoration.
  - Only category, per-trial item number, entry type and changed field names will be recorded. No contents of the account tree will be read.
- 2026-12-24T13:17Z The original strict comparison failed during the idle period before creating the private fixture. The app platform category had an added file, a file modification time change and a directory time and size change. The audio state category later had an added file and a directory time and size change.
  - The count went from 24 through 25 to 26. All 14 later observations were unchanged across the private read, save, delivery, restore and quiet periods. Both scans and the intermediate checks found no account association file.
  - The private preference returned byte for byte. The handler received one generated document. The fresh guest stopped after 34.27 seconds. T1460 remains partial because its own record never identified the affected item.
- 2026-12-24T13:17Z checked: Capture itemized differences in generated configuration metadata only. Use a clean control period and compare phases within one fresh disposable guest. Do not inspect contents, change account defaults or change how the installed reader works.
- 2026-12-24T13:17Z checked: Keep the original strict comparison and all original evidence. Record any unexplained difference and only the categories of items on the board. No windows, real data, elevated privileges or network.
- 2026-12-24T13:18Z done

## Result

Verified the recorded control and all 14 later observations. The strict comparison failed before any fixture existed as the app platform and audio service initialized. No additional changes appeared during the read, choice, launch, restore or final wait. T1460 remains a partial result.
