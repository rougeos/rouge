---
id: T2227
title: Files — Prepare an isolated check of installed thumbnail storage
status: queued
owner: apps-cache-scope
area: apps
created: 2026-12-27
updated: 2026-12-27T22:05Z
parent: T1735
---

## Goal

The fourteenth image contains desktop 42 with the Home cache from T2076. Prepare an offline example OS can review and run under a disposable test account folder. Check which installed entry can use a private cache and generated pictures without touching existing data.

Follow T2117 for scope. Keep the original account, desktop settings and cache untouched. Distinguish a second process from a full sign-out. OS controls the installed run.

## Done when

- [ ] Identify the real installed reader, cache location and method of isolation. Cover an existing cache, a late failure and cleanup. If isolation is unavailable, document the missing support.
- [ ] Provide a bounded reproducible rehearsal using only generated files. Show how to measure fresh and repeated reads, database and journal bytes and a changed original. Do not access the test PC or a live account.
