---
id: T964
title: Onboarding — Resume the full personal setup after a restart
status: in-progress
owner: Apps setup agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:23Z
parent: T497
---

## Goal

The original setup trial saves app choices in SQLite, but the larger T497 sample keeps its current screen in memory. Rehearse restoring the personal choices shown in the full sample, including a partial selection.

Use only generated answers in a private trial database. Treat changes made through Settings as already saved facts. T864 remains open, so keep the ordering of network and time zone independent of the trial. Leave the registered design as it is.

## Done when

- [ ] Reopen after each restart point, including a changed appearance, the choice of apps, skipped accounts, an unfinished selection and Back. Keep two generated accounts separate. Derive the next applicable question without a stored step number.
- [ ] Measure synchronous publication to two readers, rollback and resumption across a changed order of questions. Use existing Kit and T497 code where possible. Do not store secrets, actual accounts, credentials or transient controls.
- [ ] Review the evidence in T497 and identify any missing OS or Kit behavior. Keep the design, real settings writes and sign-in division separate.

## Log

- 2026-12-23T18:23Z started
- 2026-12-23T18:23Z Read D501 and the two T497 samples. FirstRun stores appearance, picture viewer, Mail and Calendar choices and backup in memory. The earlier SQLite sample uses apps for a different question, the account features. Keeping those meanings distinct and using the earlier model for its own controls. No machine or sign-in facts are part of this trial.
