---
id: T1125
title: Files — Compare file managers and prioritize missing workflows
status: done
owner: Files research agent
area: apps
created: 2026-12-24
updated: 2026-12-24T00:24Z
parent: T775
---

## Goal

Owner, 2026-12-24 UTC, in T775

Also, get an agent to start a competitive analysis of other OSes file explorers (+ popular 3rd parties), to understand what key features we might want to implement.

Compare the everyday workflows in built-in file browsers and popular alternatives with what Files actually does. Cover entry points, speed with a keyboard, accessibility, safety and recovery as well as feature differences.

## Done when

- [x] Check first-party sources for built-in and third-party file managers with links and dates. Mark anything not verified and distinguish documented behavior from hands-on use.
- [x] Map the findings to the existing browser, live work, design samples and open decisions. Rank the gaps with concrete examples of what someone could do. Identify reusable Kit needs and separate architecture choices.
- [x] Review the recommendations and land the comparison. Keep larger product decisions for their own owner questions.

## Log

- 2026-12-24T00:10Z started: Checking which workflows ship, which have designs, and which need platform support before reviewing public product guides.
- 2026-12-24T00:11Z The Linux entry point currently shows a read-only list in one window. Search matches names in that listing and only folders open.
  - The cache, transfer queue, chooser, and preview readers support more than the window offers. I am tracking these separately from the design samples.
- 2026-12-24T00:14Z Read product guides for Finder, File Explorer, GNOME Files, Dolphin, Directory Opus, Total Commander and ForkLift.
  - Dolphin separates a local filter from a search through subfolders. Windows documents keyboard access to sort controls. Opus compares both files at a conflict and Total Commander previews every rename.
- 2026-12-24T00:18Z checked: Check first-party sources for built-in and third-party file managers with links and dates. Mark anything not verified and distinguish documented behavior from hands-on use.
- 2026-12-24T00:18Z The draft ranks six workflows. First finish Open and Save, selection and preview across views, then transfers and recovery.
  - For a new capability, try sorting by modification date and size. The same facts can support search results and a comparison at a duplicate name.
  - Kept storage, index coverage, remembered settings and cross-volume behavior separate from the interaction proposals.
- 2026-12-24T00:18Z checked: Map the findings to the existing browser, live work, design samples and open decisions. Rank the gaps with concrete examples of what someone could do. Identify reusable Kit needs and separate architecture choices.
- 2026-12-24T00:18Z Draft ready for Apps review. Matched all 26 public links to the publisher pages consulted and checked local links and section anchors from the proposed location.
  - This is a source and documentation review. No additional live product, installed image or screen reader checks were run.
- 2026-12-24T00:20Z Reviewed the ranked workflows against the Linux entry point, current design work and publisher guides. The first new trial, T1130, measures what sorting by size and modification date would cost. Open and Save, Quick Look and transfer recovery remain ahead of it.
  - Corrected the outdated Files entry in the spec index. The comparison distinguishes documented features, sample designs and the current browser.
- 2026-12-24T00:21Z checked: Review the recommendations and land the comparison. Keep larger product decisions for their own owner questions.
- 2026-12-24T00:21Z done
- 2026-12-24T00:24Z Documented the six ranked workflows and linked the data trial in T1130.

## Result

Landed the [comparison](../specs/files-comparison.md) on main in 6f61c00b0. It covers seven managers using 26 publisher guides. I checked 29 local links and the current browser against the design samples. The comparison has no hands-on timing or screen reader claims.

First finish reliable opens and saves, Quick Look across views and recoverable transfers. T1130 measures a new capability shared by search and conflict review, sorting by modification date and size.
