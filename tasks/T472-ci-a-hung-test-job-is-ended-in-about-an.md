---
id: T472
title: CI: a hung test job is ended in about an hour, not six
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T12:19Z
---

## Goal

A test job that hangs is ended at about three times its usual length, not after hours.

Found on 2026-12-22: the containers part of the accounts tests (7 minutes) ran 46 minutes on main until its runner was lost, with no log. The job's limit was 355 minutes.

## Done when

- [x] The accounts, updates and integrity test jobs have limits near three times their longest measured part
- [x] os/docs/ci.md says the limits, why, and what is done with a lost runner

## Log

- 2026-12-22T12:19Z Coordinator: limits set to 75 (accounts), 100 (updates) and 90 (integrity) minutes, from 355, 240 and 180; the rule and the measurements are in os/docs/ci.md. The lost job was run again by itself (run 51037532333, attempt 2)
- 2026-12-22T12:19Z checked: The accounts, updates and integrity test jobs have limits near three times their longest measured part
- 2026-12-22T12:19Z checked: os/docs/ci.md says the limits, why, and what is done with a lost runner
- 2026-12-22T12:19Z done
