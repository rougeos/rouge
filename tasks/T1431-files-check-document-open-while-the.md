---
id: T1431
title: Files — Check document Open while the parent listing is refreshing
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:04Z
parent: T644
---

## Goal

T1424 reproduced an outdated folder Open through a table and command. Check whether the existing single and multiple document controllers also send requests for an old listing after a second window moves the parent. Include an ordinary open and an unrelated change as comparisons.

## Done when

- [ ] Use generated fixtures and a recording recipient. Identify which presses make requests and which replies remain visible, including Open With where applicable. Separate the current wired browser from controllers for the proposed views.
- [ ] Record the smallest repeatable case and the command that should decide it. Do not change the pending Q535 or the document handoff rules.

## Log

- 2026-12-24T12:02Z started
- 2026-12-24T12:02Z At 20a7de653 the wired browser offers Open for directories only. The single-document row controller supplies a cache check to Open and Open With. The multiple-document controller receives row objects with no listing check. Preparing paired held and refreshed reads with recording recipients.
- 2026-12-24T12:04Z First controlled replay confirmed grouped Open submitted both paths under a known stale parent. The recorder saw both replacement contents. With no parent it received the same paths and returned fileMissing. The guarded row and its existing chooser sent no Open or default write. Checking the lifetime of replies and a sibling rename that reuses the rows.
