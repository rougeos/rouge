---
id: T889
title: Store — Find apps in an offline catalog and follow a refresh
status: in-progress
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T15:33Z
parent: T508
---

## Goal

T807 names the catalog folder for each source. The Store needs to find an app using those listings before it knows which ID to look up. It should still browse the most recent usable catalog offline.

Use the published sample metadata, generated listings and T817’s source replies in isolation. Compare them with the T508 search and category design. Measure the cost of finding an app without making a network request per row. Keep access and installation decisions with the service.

## Done when

- [ ] Trace a known catalog entry from the source to discovery and its detail page. Keep source and app ID together. Check search, language fallback, duplicate names and two sources with the same ID.
- [ ] Measure first usable results, search and replacement with thousands of generated listings. Cover an offline restart, a disabled source, an absent catalog and a refresh that finishes out of order. Report any Kit or OS dependency before choosing storage.

## Log

- 2026-12-23T15:29Z started
- 2026-12-23T15:29Z Tracing the published catalog samples to the Store search and detail path. All reads and measurements use local fixtures, with no changes to the design.
- 2026-12-23T15:31Z T807 supplies a replaceable AppStream folder. Its restricted reader looks up one known ID. T817 supplies the folder and when the source answered, with no listing reader.
  - The local Python standard library can read the sample XML. I am using it only for generated and repository fixtures. A supported reader for a catalog from a publisher remains open.
- 2026-12-23T15:33Z Read the T807 catalog example and the packaged T702 Preview metainfo. Both Preview target labels supplied the same XML. Its title, summary, description and license are present. It has no categories, publisher or release.
  - The scratch source now combines these fixtures with 5,400 generated desktop listings from the T508 design. Testing the exact Store filter alongside precomputed search text, with no Look per row.
