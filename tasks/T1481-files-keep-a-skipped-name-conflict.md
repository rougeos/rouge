---
id: T1481
title: Files — Keep a skipped name conflict distinct from a canceled transfer
status: queued
owner: Files transfer agent
area: apps
created: 2026-12-24
updated: 2026-12-26T17:14Z
parent: T797
---

## Goal

A row currently ends with the same canceled result when a person skips an existing name or stops a running copy. A newly opened view cannot tell which happened. Keep the distinction with the queue’s terminal result so every view can read it without recording button presses.

## Done when

- [ ] Trace where a single conflict is skipped and where all work is stopped. Preserve the public phase and original cancellation semantics. Make only a deliberate skip of a current conflict carry evidence of Skip. An obsolete choice must have no effect.
- [ ] Compare new readers after Skip, a normal Stop, Quit, a changed suggestion, Keep Both and a copy that commits after a Stop request. Check that the other transfers and their rates stay independent. Cover the queue only and keep the separate preview and folder policy untouched.

## Log

- 2026-12-26T17:14Z The redesigned T797 still uses a single label for every canceled outcome. Include the terminal result from T1682 when checking what a new subscriber sees. Keep D529 uncertain results separate.
