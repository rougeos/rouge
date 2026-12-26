---
id: T889
title: Store — Find apps in an offline catalog and follow a refresh
status: done
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T15:39Z
parent: T508
---

## Goal

T807 names the catalog folder for each source. The Store needs to find an app using those listings before it knows which ID to look up. It should still browse the most recent usable catalog offline.

Use the published sample metadata, generated listings and T817’s source replies in isolation. Compare them with the T508 search and category design. Measure the cost of finding an app without making a network request per row. Keep access and installation decisions with the service.

## Done when

- [x] Trace a known catalog entry from the source to discovery and its detail page. Keep source and app ID together. Check search, language fallback, duplicate names and two sources with the same ID.
- [x] Measure first usable results, search and replacement with thousands of generated listings. Cover an offline restart, a disabled source, an absent catalog and a refresh that finishes out of order. Report any Kit or OS dependency before choosing storage.

## Log

- 2026-12-23T15:29Z started
- 2026-12-23T15:29Z Tracing the published catalog samples to the Store search and detail path. All reads and measurements use local fixtures, with no changes to the design.
- 2026-12-23T15:31Z T807 supplies a replaceable AppStream folder. Its restricted reader looks up one known ID. T817 supplies the folder and when the source answered, with no listing reader.
  - The local Python standard library can read the sample XML. I am using it only for generated and repository fixtures. A supported reader for a catalog from a publisher remains open.
- 2026-12-23T15:33Z Read the T807 catalog example and the packaged T702 Preview metainfo. Both Preview target labels supplied the same XML. Its title, summary, description and license are present. It has no categories, publisher or release.
  - The scratch source now combines these fixtures with 5,400 generated desktop listings from the T508 design. Testing the exact Store filter alongside precomputed search text, with no Look per row.
- 2026-12-23T15:35Z The original Store filter found Preview from “pictures PDF”. Local detail retained the exact source and app ID. No network lookup is needed to browse. The selected Preview alone asked the controlled Look reader for a build.
  - The sample’s ID-only selection picks the first of two sources. The trial kept three matching names distinct, including the same ID offered twice. French Canadian, French and untranslated fallbacks worked separately per field.
  - Replacement at the same path and timestamp took effect. Superseded reads, refreshes and details were ignored. An invalid replacement left the previous results visible. Disabled, unfetched and absent catalogs stayed distinct.
- 2026-12-23T15:35Z checked: Trace a known catalog entry from the source to discovery and its detail page. Keep source and app ID together. Check search, language fallback, duplicate names and two sources with the same ID.
- 2026-12-23T15:35Z Six fresh Node runs with 5,407 listings on the shared Mac took a median 402 ms to return the first 24 audio matches from the large source, with a 2,178 ms maximum. The first results from both sources took 533 ms. Replacement took 517 ms. Timing includes the Python reader, no drawing or network.
  - For 306 searches the T508 filter took 2.58 ms median. Preparing text once took 0.90 ms per query with the same results in order. Offline return took 1.00 ms. A separate 24-return trial preserved the sorted slice at offset 2,040 and rebuilt it after replacement.
  - Before choosing storage, ask Kit and OS for a bounded AppStream reader outside the UI process. Clarify multiple branches for one ID, catalog access and icon decoding. T669 remains pending for a publication and real icon pair.
- 2026-12-23T15:35Z checked: Measure first usable results, search and replacement with thousands of generated listings. Cover an offline restart, a disabled source, an absent catalog and a refresh that finishes out of order. Report any Kit or OS dependency before choosing storage.
- 2026-12-23T15:37Z The repeat procedure passed. Across both sets of six fresh processes, first results took 743 ms median and both sources took 862 ms. The fixture reader accounted for 722 ms. Replacement took 631 ms and offline return 1.01 ms.
  - The 612 search comparisons returned identical keys in the same order. Median original and prepared times were 3.02 and 0.94 ms. High variability on the shared Mac makes this a relative comparison only. No production storage, network or GUI changes.
- 2026-12-23T15:37Z blocked: Waiting for Apps review of the isolated measurements and reader requirements.
- 2026-12-23T15:38Z unblocked
- 2026-12-23T15:38Z Reviewed the source trace for Preview, the controlled replacement cases and both groups of timings. T516 will give the signed Store the read-only catalog parent in a later stage. Open the current files again even when the refreshed folder has the same path and timestamp. Q522 and Q523 ask about index reuse and screenshot loading.
- 2026-12-23T15:39Z done

## Result

The offline trial and timings landed in 9e1b4eacb. Preview was found using its packaged text in a sample of 5,407 listings. All 612 queries had matching results before and after preparing the search text.

This covers local fixtures. A production reader, multiple branches per ID, the sandbox grant and verification on a real catalog are still open. See T508, T892 and T893.
