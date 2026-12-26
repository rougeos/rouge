---
id: T1849
title: Onboarding — Keep setup progress below the limit while editing
status: in-progress
owner: Onboarding progress agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:46Z
parent: T497
---

## Goal

T1848 found that a small record in a default Kit database can take more than the 1 MiB setup allowance while it is open. Compare a bounded way of saving that keeps an acknowledged edit readable on restart, including when another reader still holds an older answer.

Use the same generated record, real framework database and disposable directory as T1848. Leave the platform defaults, app package and storage choice alone.

## Done when

- [ ] Compare ordinary edits and a reader that holds an old value across them. Measure total disk use while open and on closing. Show whether the trial can stay within the allowance, distinguish refusal from a saved edit and retry after the reader releases.
- [ ] Reopen from a new process and compare with the last acknowledged edit, including an interruption while the database is open. Include a control, a bounded replay and the limits on applying this to the installed setup.

## Log

- 2026-12-26T23:46Z started
