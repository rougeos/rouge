---
id: T889
title: Store — Find apps in an offline catalog and follow a refresh
status: queued
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T15:28Z
parent: T508
---

## Goal

T807 names the catalog folder for each source. The Store needs to find an app using those listings before it knows which ID to look up. It should still browse the most recent usable catalog offline.

Use the published sample metadata, generated listings and T817’s source replies in isolation. Compare them with the T508 search and category design. Measure the cost of finding an app without making a network request per row. Keep access and installation decisions with the service.

## Done when

- [ ] Trace a known catalog entry from the source to discovery and its detail page. Keep source and app ID together. Check search, language fallback, duplicate names and two sources with the same ID.
- [ ] Measure first usable results, search and replacement with thousands of generated listings. Cover an offline restart, a disabled source, an absent catalog and a refresh that finishes out of order. Report any Kit or OS dependency before choosing storage.
