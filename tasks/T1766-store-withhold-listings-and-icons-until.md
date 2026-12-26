---
id: T1766
title: Store — Withhold listings and icons until their source is confirmed
status: in-progress
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:38Z
parent: T1727
---

## Goal

T1761 saw the old catalog under the replacement address, including its title and both icon sizes. OS T1765 will record the source that supplied the catalog. Kit will return an unknown origin for older replies.

Use that answer before reading a folder or publishing a saved result. Preserve a second verified source while the first is unresolved. Exercise both Store readers in a private copy of T1760 with generated data while the service and Kit changes are in progress.

## Done when

- [ ] Reproduce a fresh import with a new source mark and the prior catalog before the first refresh. Cover missing and mismatched origin, a failed refresh and a successful refresh with identical catalog bytes. Keep lookups, text, icons and saved selections tied to the right source.
- [ ] Check reconnection, another window and a delayed prior read. Count local and network calls. Make the private patch and replay available for review, distinguishing the proposed Kit answer from its eventual implementation.

## Log

- 2026-12-26T19:38Z started
