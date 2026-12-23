---
id: T913
title: Store — Follow the installed apps and their sources as a catalog changes
status: queued
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T16:31Z
parent: T508
---

## Goal

Read the account’s installed apps with Kit T817 and use that answer to select the matching access report in T885. Keep the app page on the source the person chose, even when the installed build came from another source. Keep missing update information distinct from a known result.

Exercise a source refresh with generated service replies. Keep the existing T508 design open for review. The choice of a persistent catalog index stays in T892.

## Done when

- [ ] Check List and the page’s Look and Access calls together. Cover a missing source, offline results, simultaneous image and account copies, and a delayed reply after changing apps or refreshing.
- [ ] Demonstrate that listing thousands of records does not start one access request per row. Check that a failed refresh preserves the last known result as stale without repeating the request.
- [ ] Review the nonvisual controller and its checks on both Linux targets before landing. Record any remaining T807 service or image dependencies.
