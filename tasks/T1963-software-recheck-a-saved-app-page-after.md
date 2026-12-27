---
id: T1963
title: Software — Recheck a saved app page after reopening the store
status: in-progress
owner: Software controller agent
area: apps
created: 2026-12-27
updated: 2026-12-27T05:17Z
parent: T508
---

## Goal

Test a page saved before a catalog moved. Reopen Software in a second process and compare the saved selection with the current source, including the case where the app returns with the same name and ID. Use private generated data and the T1869 observations. Keep the installed service check separate.

## Done when

- [ ] Exercise the Software controller with a changed source, a missing or unavailable answer and an unchanged second source. Record which pages can offer Install and which requests reach a recording service.
- [ ] Check a fresh selection after the catalog returns and a change between reopening and pressing Install. Separate evidence from the replay, installed image observations and work still required.

## Log

- 2026-12-27T05:17Z started: Compare a selection held across processes with each current catalog. Record what would reach Install without installing anything.
