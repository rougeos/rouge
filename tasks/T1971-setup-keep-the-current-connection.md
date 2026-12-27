---
id: T1971
title: Setup — Keep the current connection separate from a join attempt
status: in-progress
owner: Setup network agent
area: apps
created: 2026-12-27
updated: 2026-12-27T06:03Z
parent: T497
---

## Goal

Use the network interface that landed with Kit 37 to show which parts of setup can already use it. Keep a join in progress, the current connection and Internet access separate. The user can still choose to continue offline.

Work only in a private sample with invented state. Keep every real network, service, password and setting untouched. Revisit the T1919 results with the Kit types.

## Done when

- [ ] Exercise a stale reply, a lost reply, a new visit and offline continuation using the current Kit types. Report which answers can be recovered and which remain unknown.
- [ ] Review the sample and give Kit or OS a small example for any gap that still blocks the page.

## Log

- 2026-12-27T06:03Z started: Try the Kit 37 network results with a private setup model and generated replies.
