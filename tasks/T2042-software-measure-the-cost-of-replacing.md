---
id: T2042
title: Software — Measure the cost of replacing one catalog among several
status: queued
owner: apps-catalog-cost
area: apps
created: 2026-12-27
updated: 2026-12-27T12:05Z
parent: T892
---

## Goal

T2040 kept a complete catalog after a restart. Its writer scans every listing to retire the previous catalog for one source, language and processor. Measure this cost at the catalog sizes seen in T1723.

Compare scanning with deleting by exact key. Use generated data and the existing SQLite schema in ignored scratch. Leave the reader choice and eviction policy open.

## Done when

- [ ] Compare the cost for one catalog and several. Check the query plan and separate the cost of finding the right catalog from writing all its listings.
- [ ] Keep the other sources and languages unchanged and recover from an interrupted change. Report bounded timings, space and what the importer needs.
