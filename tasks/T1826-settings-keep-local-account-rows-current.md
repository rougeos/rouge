---
id: T1826
title: Settings — Keep local account rows current when access changes
status: queued
owner: Settings accounts agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:56Z
parent: T498
---

## Goal

OS T1813 proposes a separate reading for each signed-in account. Check how two Settings windows follow it when an administrator loses access while looking at someone else’s row.

Use invented readings in a private trial only. Keep the service, account data, credentials, Kit client and T372 design untouched.

## Done when

- [ ] Distinguish a complete list with nobody else, a partial list, an ordinary account and an unavailable reading. Keep inherited choices distinct from a plain keyboard variant and unavailable information.
- [ ] Check rows, counts, search, selection and pending edits in two windows as coverage, rights or the viewer change. A late reading or a replacement account with the same name must never revive an old action.
- [ ] Give Apps a replay and any specific gaps to raise with OS and Kit before the first stage. Separate assumptions from the published proposal.
