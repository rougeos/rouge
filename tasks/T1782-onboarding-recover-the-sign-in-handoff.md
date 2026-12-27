---
id: T1782
title: Onboarding — Recover the sign-in handoff after a lost confirmation
status: done
owner: Setup resumption agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:44Z
parent: T497
---

## Goal

The system now reports the first account’s state (T863, spec 26 section 6.9). An interrupted confirmation can return no answer even when the person should proceed to sign-in.

Compare the T497 sample with a proposed handoff using only generated state labels. Check that Onboarding starts for the right person only after sign-in, including after a restart. Account creation and recovery stay with the system (D528). Leave the preview unchanged.

## Done when

- [x] Check completion, starting over, a lost answer followed by each state, an unavailable reading and a late answer from an earlier visit. No automatic second submission or replay of the recovery step.
- [x] Give a repeatable comparison for the first and a later sign-in. Report what the installed handoff still needs. Use no personal data, credentials, live services or account changes.

## Log

- 2026-12-26T20:41Z started
- 2026-12-26T20:42Z Spec 26 §6.9 separates a finished confirmation from a definite restart and a lost answer. A fresh state can close computer setup without identifying a person or proving they can sign in.
  - T497 simulates success in one visit. The comparison will keep interrupted computer setup separate from the desktop opening personal setup for the signed-in account.
- 2026-12-26T20:43Z Ten generated outcome paths passed. A lost or unavailable confirmation led to a fresh reading. New required an explicit start, not-new left setup, and an unavailable or missing reading waited.
  - A late completion could not advance a newer visit. A late new reading could not reopen setup. The generated model can only choose a next step. It cannot resubmit or replay recovery.
- 2026-12-26T20:43Z checked: Check completion, starting over, a lost answer followed by each state, an unavailable reading and a late answer from an earlier visit. No automatic second submission or replay of the recovery step.
- 2026-12-26T20:44Z Two runs matched across eleven fresh processes each. The first visit resumed its unfinished choice, a later sign-in started with an empty set, and an explicit skip survived. Late results from either visit were ignored.
  - The sample treats Later and a missing choice alike. Installed work still needs the desktop handoff after real sign-in and distinct per-account answers, skips and edits. Generated replay and notes are under build/t1782. T497 is unchanged.
- 2026-12-26T20:44Z checked: Give a repeatable comparison for the first and a later sign-in. Report what the installed handoff still needs. Use no personal data, credentials, live services or account changes.
- 2026-12-26T20:44Z I replayed ten outcomes, five computer restarts and six personal restarts. In a separate 256 combinations of answered, skipped, unfinished and untouched choices, a delayed reply from computer setup or a previous person never changed the new visit.
  - These were generated decisions about what to show next. The sample still simulates success and sign-in. Only a real session identifies the person whose answers to read.
- 2026-12-26T20:44Z done

## Result

After a lost confirmation the generated flow asked for current machine state. It could leave computer setup without knowing who would sign in. Personal setup read answers only for the signed-in visit.

Ten outcome paths, eleven fresh starts and 256 combinations of personal choices passed. The installed sign-in handoff remains with T1757 and T497.
