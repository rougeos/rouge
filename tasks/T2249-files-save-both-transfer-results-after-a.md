---
id: T2249
title: Files — Save both transfer results after a brief lock
status: queued
owner: apps-transfer-answer
area: apps
created: 2026-12-27
updated: 2026-12-27T23:50Z
parent: T856
---

## Goal

T2247 found that when two transfers finish together only a name conflict gets a second chance to save its result. Retain a known success or failure with the same care. Do not repeat the transfer.

Change only the live queue and focused checks. Keep the design and shutdown policy unchanged.

## Done when

- [ ] Reproduce all four paired losses on the original queue and keep both results in both readers and after reopen. Neither transfer may run twice.
- [ ] Give a claimed job at most one extra write after a busy result. Test a second refusal, superseded attempts and answers, cleanup, Stop and close. Check Files types and the focused transfer suites.
- [ ] Review the signed change with Apps. Confirm both Linux architectures and the landed source with Kit.
