---
id: T1913
title: Files — Recheck saved selection when a restored folder returns
status: queued
owner: Files restore agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:18Z
parent: T1906
---

## Goal

T1906 found that a failed first listing permanently skips the saved identity check. Resume that check when the same visit first becomes readable, using D517’s original evidence. Keep the unavailable location saved and reuse existing retry notifications.

Retire pending work on navigation, search, a later selection or Close. Never revive an earlier selection by name after an identity mismatch. Keep the change inside existing Files logic. Leave the approved T866 design and its separate dependency on T951 alone.

## Done when

- [ ] The original item can recover its highlight after a temporary failure. No replacement is selected, no timed polling is added and a late reply cannot override a newer action.
- [ ] Review the paired T1906 replay and regression checks. Record remaining native checks for both Linux targets.
