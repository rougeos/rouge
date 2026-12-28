---
id: T1655
title: kit-canvas snapshot: add --locale option for localized screenshots
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-27T21:40Z
parent: T165
---

## Goal

Support rendering canvas entries in a requested locale from kit-canvas snapshot (for example --locale <tag>), driving both @rouge-kit/intl app chrome and entry fake data.

Today kit localization is at stage 1 (English plus KIT_LANG=pseudo-long), so T1653 is building the website screenshot pipeline with <locale> in asset paths using English first and falling back to English when a locale shot is absent.

Once stage 4 translation catalogs land under T165, this option lets T1653 regenerate localized light and dark website screenshots for every language the website ships (initial target language list to be confirmed with the owner).

## Done when

- [ ] kit-canvas snapshot accepts a locale option and renders @rouge-kit/intl strings and entry data in that locale
- [ ] Works with kit/apps/canvas/dev/snapshot-mac and emits locale metadata in the snapshot JSON summary
- [ ] Checked and landed on main

## Log

- 2026-12-26T13:09Z assigned: kit-coordinator
- 2026-12-26T13:09Z blocked: stage 4 of localization (T165): there are no translations yet
- 2026-12-27T21:40Z unblocked
- 2026-12-27T21:40Z Can go on: there are translations now (T1921). Left: `--locale` for the snapshot command.
