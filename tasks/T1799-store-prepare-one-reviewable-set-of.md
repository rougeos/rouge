---
id: T1799
title: Store — Prepare one reviewable set of catalog changes for integration
status: queued
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:30Z
parent: T1766
---

## Goal

T1798 combines changes from several private trials. Integration after OS T1765 needs a reviewable Store change and focused checks that will run from the normal app test suite. Avoid depending on the order of those private trials.

Prepare the comparison in a private archive using the published reader and update change. Keep production integration under T1766.

## Done when

- [ ] Consolidate the Store changes and a compact set of meaningful regression tests. Verify an independently applied change against the agreed reader with clean dependencies. No product change to Kit, OS or the shared checkout.
- [ ] Show that the tests catch the stale listing, repeat refresh, disputed Install and misleading source confirmation. Give a short replay, file list and any limits. Leave the shared Linux and installed checks to T1766.
