---
id: T033
title: Choose: which list an app reaches for by default
status: queued
owner: the owner
area: design
created: 2026-12-16
updated: 2026-12-16T23:33Z
blocked: waiting for the owner's choice
parent: T023
---

## Goal

During a fling while the app is busy for 500 ms, the React list never shows a blank row but stalls about 350 ms; the template list keeps scrolling (longest gap 47 ms). (Q88)

**Where to look:** nothing to look at; the measurements are in `kit/docs/lists.md`.

**Options:**

- Keep both as equals and state the trade where they are chosen (today)
- Plain rows default to the template list; the React list is for rows that need full components

**The orchestrator's lean:** the second.

## Log

- 2026-12-16T23:33Z blocked: waiting for the owner's choice
