---
id: T979
title: Store — Match the app page to the catalog after a refresh
status: queued
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:04Z
parent: T508
---

## Goal

A search result can point to the default branch while the service now offers a different build. A page should never borrow a different branch’s description or pictures. Keep the original source and app ID through a refresh.

Connect the offline result from T889 and the T508 branch trial to the current Store controller in a generated test. The service supplies the final branch and commit. Use local data only. T892 and T893 cover caching between launches and loading external pictures.

## Done when

- [ ] Check one app in two sources with different defaults, a changed branch for the same ID, a missing exact bundle, a disabled source and a late answer during refresh. Show which description, offer and installed copy belong to each state.
- [ ] Repeat a catalog replacement at the same path and timestamp. Count List, Look and Access calls. No request per search result or network lookup on an automatic reread.
- [ ] Review the evidence with the current Store code. Put any change for the shipped controller through both Linux targets. Keep the registered design and the real install check separate.
