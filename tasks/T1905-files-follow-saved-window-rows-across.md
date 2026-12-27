---
id: T1905
title: Files — Follow saved window rows across Close, Quit and restart
status: queued
owner: Files lifecycle agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:57Z
parent: T1678
---

## Goal

OS reported 48 rows on the test PC after the T1770 shortcut check. An earlier reading had 47. Find out whether closing a restored browser with the keyboard leaves its row. Distinguish an unrecovered window from an explicitly closed one.

Use generated data with the real Files entry point and database in a recording host. Leave all existing user and test PC rows intact. Keep Q540 open.

## Done when

- [ ] Start with a known set of saved windows. Count keys before and after close by shortcut, the close button, reopening, Quit and a fresh start with and without an offer. Compare the installed revision with current main.
- [ ] Identify which sequences can account for one more row. Preserve evidence, give a short replay and say what only the installed test can establish.
