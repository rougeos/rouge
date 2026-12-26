---
id: T1716
title: Store — Check saved search results against the current sources offline
status: in-progress
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:48Z
parent: T1705
---

## Goal

Use the proposed T1707 interface and the T1697 index to test when the Store can show saved results. A source can change without changing its name, path or last check time. A different source may still be current.

Use generated catalogs and replies with the real Kit reader. Keep the experiment local and separate from T508. No real source changes, network calls or installations.

## Done when

- [ ] Change one source while a second stays current. Check the list, selected page, icon and install offer across offline restart, disable, replacement, a catalog change and re-enabling. Show which sources are read again.
- [ ] Exercise a change during a read, out-of-order replies, a lost connection and an unchanged refresh. With missing marks or an older service, withhold unproven saved results without a loop.
- [ ] Provide a repeatable trial and report any gaps to the owners of T1707 and the search index. Distinguish the experiment from the installed Store.

## Log

- 2026-12-26T15:48Z started: Checking T1707 List and Watch with the actual Kit reader against generated offline catalogs and T1697. Focus is continuity, withdrawal of stale results and bounded re-reading.
