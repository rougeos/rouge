---
id: T1475
title: Settings and Files — Follow a preferred viewer that leaves and comes back
status: done
owner: Settings defaults agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:39Z
parent: T645
---

## Goal

T1454 covered two explicit changes. Check whether a person’s preference survives the disappearance of the chosen desktop entry, a remaining viewer becoming the only one, then the chosen entry returning. Compare a first inferred choice with an explicit one.

## Done when

- [x] Use only generated viewers and process-private settings in a single isolated disposable arm64 account as in T1454. Use public readers and an explicit choice only. Do not open any app, change the real account or exercise blocked paths. Confirm shutdown and keep an offline replay.
- [x] Compare fresh Files and Settings reads before, during and after absence with the exact saved file. Check all writes and distinguish an unavailable choice from an unreadable preference. Leave future fallback and reset decisions open.

## Log

- 2026-12-24T13:33Z started
- 2026-12-24T13:33Z The installed Kit source distinguishes onlyApp, savedAppUnavailable and choicesUnreadable. Settings and Files use separate entry points to read the same choice.
  - I will start with one generated text viewer and no preference, save one explicit choice, then inspect the unchanged private file and fresh readers with its entry absent and present. An independent unreadable fixture will exercise readers only.
- 2026-12-24T13:34Z Verified 66 bundled source inputs at d0a7d7d63. Three recording-only controls passed before guest use. The generated trial uses 11 fresh processes and only one explicit Settings save.
  - Normal host pressure, 200 GiB available and a fresh guest path. The read-only unreadable case uses a separate private configuration directory.
- 2026-12-24T13:35Z The single guest stopped at 31.12 s. The PID and independent status checks confirmed shutdown and both locks released. The only external metadata changes were two audio entries during idle, before any fixture work. The monitored account settings and association trees stayed unchanged across all 11 fresh processes.
  - Only one private preference was written. Both readers agreed in all 12 pairs. No viewers or blocked actions were invoked.
- 2026-12-24T13:35Z checked: Use only generated viewers and process-private settings in a single isolated disposable arm64 account as in T1454. Use public readers and an explicit choice only. Do not open any app, change the real account or exercise blocked paths. Confirm shutdown and keep an offline replay.
- 2026-12-24T13:35Z With no saved preference the sole viewer was inferred, two viewers had no default, and a different sole viewer could be inferred. Saving A while it was the only viewer changed its source from onlyApp to person.
  - When A disappeared, B alone gave savedAppUnavailable rather than an inferred default. Returning A restored the explicit choice. The same 134 bytes, inode and modification time persisted. A separate unreadable configuration gave choicesUnreadable and no Settings save action.
  - Offline replay passed with python3 -B build/t1475/check.py. This covers fresh reads. No live update, fallback or reset policy was tested.
- 2026-12-24T13:35Z checked: Compare fresh Files and Settings reads before, during and after absence with the exact saved file. Check all writes and distinguish an unavailable choice from an unreadable preference. Leave future fallback and reset decisions open.
- 2026-12-24T13:39Z I checked all 12 pairs of independent Files and Settings reads. They agreed through disappearance, return and the separate unreadable case. The single explicit choice kept its contents and modification time.
- 2026-12-24T13:39Z done

## Result

A saved viewer that goes away remains the person’s choice. Both readers report it missing and use it again on return. This was a fresh-read check with generated entries. It did not test live notification or launch.
