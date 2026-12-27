---
id: T2006
title: Setup and Settings — Distinguish an early refusal from a replaced connection attempt
status: queued
owner: Setup reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:19Z
parent: T1971
---

## Goal

OS T898 distinguishes an early refusal that leaves a prior request running from one after a lookup that has ended the prior request. Check what the Settings and setup readers can show with Kit T1897 and the T1971 model when replies arrive out of order.

Use generated state and pretend calls only. Do not connect to a network or use credentials. Leave the design rounds and OS service alone.

## Done when

- [ ] Compare both refusal orderings with a delayed state update, a late answer from the prior request and an offline choice. Check for misleading status or a repeated join.
- [ ] Review what the shared reading can and cannot prove. Report any missing Kit signal with a small example.
