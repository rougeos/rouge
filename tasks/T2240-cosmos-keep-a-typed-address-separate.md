---
id: T2240
title: Cosmos — Keep a typed address separate from a page update and a profile switch
status: queued
owner: apps-cosmos-address
area: apps
created: 2026-12-27
updated: 2026-12-27T23:05Z
parent: T503
---

## Goal

A page redirects while someone is typing in the address bar or searching in the palette. Personal and Studio both have the same site open. Compare a continued edit, Cancel and Submit before and after a change of profile.

Try the navigation controller with a recording host. Keep this independent of the design review. Leave the lifetime of an unfinished edit open.

## Done when

- [ ] Use the existing sample controller and the proposed Kit page updates. Count navigation calls and show the current address, draft and destination profile through a late update, a tab change, a completed or cancelled switch and a return.
- [ ] Compare a draft scoped to a page and profile with a shared draft. Check stale submissions and cancellation after a redirect. Leave a repeatable example and identify what needs a real engine or a design choice.
