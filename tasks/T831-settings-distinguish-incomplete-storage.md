---
id: T831
title: Settings — Distinguish incomplete storage readings and account overrides
status: queued
owner: Settings storage agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:27Z
parent: T802
---

## Goal

Use the coverage and program locations agreed with OS in T803. A partial list of apps must never look like an empty inventory. An account copy and an image copy can share an app ID.

Prepare generated examples using the T813 accounting and T817 List reader. Keep the service fields open until OS proposes them. No changes to the design or account access policy.

## Done when

- [ ] Exercise measured zero, partial and unavailable categories, retained data, an account override and unmatched bytes. Withhold unsupported totals without losing measured categories.
- [ ] Compare the examples with the T803 proposal. Agree on which copy starts and how account and image usage stay separate. Pass any missing cases back to OS before connecting live readings.
