---
id: T1782
title: Onboarding — Recover the sign-in handoff after a lost confirmation
status: queued
owner: Setup resumption agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:41Z
parent: T497
---

## Goal

The system now reports the first account’s state (T863, spec 26 section 6.9). An interrupted confirmation can return no answer even when the person should proceed to sign-in.

Compare the T497 sample with a proposed handoff using only generated state labels. Check that Onboarding starts for the right person only after sign-in, including after a restart. Account creation and recovery stay with the system (D528). Leave the preview unchanged.

## Done when

- [ ] Check completion, starting over, a lost answer followed by each state, an unavailable reading and a late answer from an earlier visit. No automatic second submission or replay of the recovery step.
- [ ] Give a repeatable comparison for the first and a later sign-in. Report what the installed handoff still needs. Use no personal data, credentials, live services or account changes.
