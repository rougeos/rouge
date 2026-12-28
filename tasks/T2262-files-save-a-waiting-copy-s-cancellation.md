---
id: T2262
title: Files — Save a waiting copy’s cancellation without clearing progress
status: queued
owner: apps-cancel-save
area: apps
created: 2026-12-28
updated: 2026-12-28T00:56Z
parent: T2031
---

## Goal

When a person cancels a waiting copy during a short database lock, keep that cancellation in history. T2260 found that a second attempt to save the answer can work, but must respect progress recorded in the meantime.

Remove the copy from the queue straight away. Never reclaim it, delay Stop or change how Files handles restored requests.

## Done when

- [ ] Show two readers and a fresh open with the canceled entry saved. The canceled copy never starts. A neighbor starts once.
- [ ] Preserve changed rows including pending progress. Keep Finish, Stop, immediate end and a second refusal bounded. Check a cancellation during the T2259 delay.
- [ ] Review the change and the Linux results on both architectures and land with Kit.
