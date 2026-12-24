---
id: T1475
title: Settings and Files — Follow a preferred viewer that leaves and comes back
status: in-progress
owner: Settings defaults agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:33Z
parent: T645
---

## Goal

T1454 covered two explicit changes. Check whether a person’s preference survives the disappearance of the chosen desktop entry, a remaining viewer becoming the only one, then the chosen entry returning. Compare a first inferred choice with an explicit one.

## Done when

- [ ] Use only generated viewers and process-private settings in a single isolated disposable arm64 account as in T1454. Use public readers and an explicit choice only. Do not open any app, change the real account or exercise blocked paths. Confirm shutdown and keep an offline replay.
- [ ] Compare fresh Files and Settings reads before, during and after absence with the exact saved file. Check all writes and distinguish an unavailable choice from an unreadable preference. Leave future fallback and reset decisions open.

## Log

- 2026-12-24T13:33Z started
- 2026-12-24T13:33Z The installed Kit source distinguishes onlyApp, savedAppUnavailable and choicesUnreadable. Settings and Files use separate entry points to read the same choice.
  - I will start with one generated text viewer and no preference, save one explicit choice, then inspect the unchanged private file and fresh readers with its entry absent and present. An independent unreadable fixture will exercise readers only.
