---
id: T1081
title: Files — Choose only visible files with Select All in Attach
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:20Z
parent: T659
---

## Goal

A multiple-file request can select every row including folders and links that are only useful for navigation. Confirmation then refuses the entire selection. A person attaching the pictures in a folder should be able to select those files in one action.

Keep navigation and deliberate mixed selections separate. Do not drop files silently to make an invalid choice fit. Use the existing listing and selection proof in the controller.

## Done when

- [ ] Reproduce in an Open request for several files with a folder, regular files, a folder link and an unavailable row. Select All chooses only eligible visible files in displayed order, including after search, filter or sort changes.
- [ ] Check the exact ordered answer and the 1,000-file limit. No silent truncation, submission of a mixed selection or stale action. Retain folder navigation, single-file and Save behavior. Run focused controller checks and types.
- [ ] Review the controller, verify both Linux targets and land with Kit. Real keyboard and menu wiring stays in T659.

## Log

- 2026-12-23T22:20Z started: Reproducing Select All in multiple-file Open on the signed chooser controller. Checking order, filter, search, navigation and whether the complete selection fits the desktop limit.
