---
id: T1218
title: Files — Check the search field after a refused selection write
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:16Z
parent: T1215
---

## Goal

Typing in Search clears the selected row. T1215 found that the database can refuse that update. The controlled value stayed unchanged, but the text in the field might still change.

Use the real Kit JavaScript dispatcher with generated data and a controlled host. Check the text, selection and list before and after the failed write. No production or design changes.

## Done when

- [ ] Trace a refused edit through the input dispatcher and compare the value sent back to the host with the visible results and selected rows. Include an accepted edit for comparison.
- [ ] Check recovery on the next edit, describe what the host proves and leave an isolated replay. Avoid native input on the owner’s Mac.

## Log

- 2026-12-24T04:16Z started
