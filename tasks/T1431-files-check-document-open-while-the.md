---
id: T1431
title: Files — Check document Open while the parent listing is refreshing
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:02Z
parent: T644
---

## Goal

T1424 reproduced an outdated folder Open through a table and command. Check whether the existing single and multiple document controllers also send requests for an old listing after a second window moves the parent. Include an ordinary open and an unrelated change as comparisons.

## Done when

- [ ] Use generated fixtures and a recording recipient. Identify which presses make requests and which replies remain visible, including Open With where applicable. Separate the current wired browser from controllers for the proposed views.
- [ ] Record the smallest repeatable case and the command that should decide it. Do not change the pending Q535 or the document handoff rules.
