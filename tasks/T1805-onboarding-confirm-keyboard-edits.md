---
id: T1805
title: Onboarding — Confirm keyboard edits through Kit’s saved answers
status: in-progress
owner: Setup answers agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:55Z
parent: T497
---

## Goal

T1778 found that the active keyboard could change while the old layout was still saved. Kit T1780 now has a reader and a test service. Use the public interface in an isolated setup controller and compare its answers with the earlier trial.

Keep setup independent of the installer and the owner’s pending design review. No real computer settings are changed.

## Done when

- [ ] Use the published Kit keyboard source and generated replies to change the layout and variant, then return to the original. Exercise an older saved value, a replaced choice, a lost reply and a restart. Count writes and check when setup can safely show a saved answer.
- [ ] Verify an unknown answer cannot advance setup and an unfinished edit survives a late reply. Give a replay and report remaining limits on the actual computer. Share any reproducible mismatch with the coordinator before changing an interface.

## Log

- 2026-12-26T21:55Z started
