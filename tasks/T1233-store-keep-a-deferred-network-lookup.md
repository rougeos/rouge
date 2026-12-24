---
id: T1233
title: Store — Keep a deferred network lookup tied to the page that requested it
status: queued
owner: Store inventory agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:50Z
parent: T508
---

## Goal

After a catalog refresh the Store defers a network lookup until the person asks again. Check what a retained Reload action from an earlier page or inventory does once the selection or the source changes.

Use the real controllers with generated service replies and no external catalog access. Keep retries of an unsuccessful local List possible.

## Done when

- [ ] Record the sequence of List, Access, Look and Refresh calls after a page or source changes and after a same-page refresh. Check actions retained during loading, failure and unmount.
- [ ] If an obsolete action can begin a new network request for the wrong page or after the person’s choice changed, prepare a focused fix and regression cases for Apps review. Verify ordinary intentional retries and source switches.
