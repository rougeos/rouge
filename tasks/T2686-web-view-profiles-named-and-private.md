---
id: T2686
title: Web view: profiles, named and private
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T02:13Z
parent: T503
---

## Goal

A profile is one set of cookies, storage and sign-ins. The browser has several side by side, and a private one that leaves nothing on the disk (kit/docs/proposals/web-view-component.md, section 4).

Today every page of an app shares one.

## Done when

- [ ] Two profiles of one app share no cookie, storage or cache, checked with the real engine
- [ ] A private profile is in memory alone and gone with its last page; nothing of it is on the disk
- [ ] A named profile is there again after a restart, inside the app's own data
- [ ] A page opened by another has its opener's profile

## Log

- 2026-12-30T02:13Z started
