---
id: T1727
title: Store — Read saved listings only from a current enabled source
status: queued
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:13Z
parent: T892
---

## Goal

Implement the read side of the Store’s SQLite search index (D538). Use the latest inventory for each source. Keep a good result through a failed refresh of the same source. Stop showing its rows immediately when the source is disabled, replaced or no longer verifiable, even if the old writer commits later.

T1725 saw two subscribers retain a withdrawn page. Use the existing catalog selection and Kit database. The catalog parser remains an independent choice in T1003. Keep the change private until the T1707 interface and tests agree.

## Done when

- [ ] Share a complete saved result across two subscribers and a restart. Show correct pages and counts for two sources even when a hidden source would take the whole page. Test same-name replacement, an unavailable inventory and a late commit.
- [ ] Retire older selections and icon references without discarding an unaffected source. Use the Store matcher, current language and architecture. A saved listing cannot confirm an install offer. Measure the first page and repeated searches with published input.
