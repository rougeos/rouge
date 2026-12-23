---
id: T1083
title: Files — Explain when a selection is too large to attach
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:31Z
parent: T659
---

## Goal

Selecting 1,001 files now keeps all of them selected, but Attach refuses the choice silently. Give the dialog the reason and the limit from the same rules that protect the answer.

Keep navigation separate from attaching documents. Prepare the controller for T659 without choosing a visual treatment.

## Done when

- [ ] Reproduce the silent refusal and distinguish an oversized file selection from an empty, mixed, stale or still filtering selection. A folder can still open.
- [ ] Use the same eligibility rule for the visible state and submission. Verify recovery at 1,000 in displayed order, including after filtering, and keep single-file Open and Save working. Run focused tests and scoped types.
- [ ] Review the controller, verify both Linux architectures and land with Kit. The design and real input checks stay in T659.

## Log

- 2026-12-23T22:28Z started: Checking the silent refusal on the signed Select All branch. Tracing the limits on observation and confirmation through deliberate filter changes.
- 2026-12-23T22:31Z On c02cc60c3, confirming 1,001 files kept the full selection and made no pin. The dialog controller gave no reason for the refusal.
  - A filter can reduce that selection to 1,000 without a prior observation. Keep the existing requirement for explicit selection and report that condition as well.
