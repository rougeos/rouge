---
id: T1224
title: Files — Check folder navigation with Orca and the corrected table row count
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:26Z
parent: T1105
---

## Goal

The original T1105 environment had no screen reader. Kit T1122 has now exercised real Orca in a hosted session. Use its text output to check what a person would hear while browsing generated files.

Use only an isolated Linux session and current shared sources with T1112. Keep the owner’s desktop untouched. No audio, native settings changes or production code.

## Done when

- [ ] Prepare a bounded replay using the existing T1105 Files trial and Kit’s hosted reader work. Identify the source revisions and distinguish the actual reader output from AT-SPI state.
- [ ] Check actual row names, count, selection and action after entering a folder and going Back. Report differences to Kit. Keep any unavailable image, braille or device checks explicit.

## Log

- 2026-12-24T04:26Z started
