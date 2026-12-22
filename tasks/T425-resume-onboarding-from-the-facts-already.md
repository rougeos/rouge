---
id: T425
title: Resume onboarding from the facts already saved
status: done
owner: onboarding state agent
area: apps
created: 2026-12-22
updated: 2026-12-22T04:21Z
parent: T412
---

## Goal

Check existing setup decisions and app lifecycle for a minimal example where a restart resumes the correct stage, including choices to skip, backtracking and unfinished input.

## Done when

- [x] Report the derivation, cases to verify and gaps without choosing product policy.

## Log

- 2026-12-22T04:18Z started: Checking how saved facts can determine the next onboarding screen.
- 2026-12-22T04:18Z The account example in spec 18 separates a requested feature from authorization and availability. The system permission dialog in spec 03 has its own rules for reappearing.
- 2026-12-22T04:18Z Sent an illustrative Calendar flow and restart checks to the coordinator. A saved answer cannot distinguish going forward from revisiting it, so exact recovery on Back needs a record of the open edit.
- 2026-12-22T04:18Z checked: Report the derivation, cases to verify and gaps without choosing product policy.
- 2026-12-22T04:21Z done

## Result

The onboarding example derives the next question from committed facts, distinguishes skip from unfinished work and restores edits to earlier answers.
