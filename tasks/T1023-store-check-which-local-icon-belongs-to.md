---
id: T1023
title: Store — Check which local icon belongs to each offered build
status: done
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:30Z
parent: T508
---

## Goal

The Store can continue with local artwork while the catalog reader and screenshot choices are open. Follow one catalog icon from a local source to the exact build on an app page. Use generated data and existing local fixtures only.

Compare the inputs the publisher and service provide with what the Store can actually read. Identify missing support in Kit or OS before adding any new public interface.

## Done when

- [x] Demonstrate a match by source and bundle with a different branch of the same ID, another source and a changed catalog. Check missing and ambiguous icons, an unavailable local variant and a reference that would require the network. No fetching or permanent caching.
- [x] Measure work for one page and a visible group against a large generated catalog. Keep stale answers out of a refreshed page. Record what a real package still needs, separately from the controlled trial.

## Log

- 2026-12-23T20:25Z started
- 2026-12-23T20:26Z The service contract gives an active catalog directory with 64 and 128 pixel PNGs by app ID. Look supplies branch and commit, with no icon or catalog revision. Kit packages SVG and metainfo, while the publisher still needs T669 to produce app-info and PNGs. Inspecting the existing public XML samples separately from generated image files.
- 2026-12-23T20:27Z Counted exact-architecture Flatpak app records in the existing public T516 XML samples. Of 3,061 aarch64 and 3,509 x86_64 records, 2,869 and 3,306 respectively declare ID.png at both 64 and 128 at scale one. Another 135 and 142 use a different cached name, while 57 and 61 declare none. The samples contain no PNG files. This is metadata coverage only.
- 2026-12-23T20:29Z First controlled Linux arm64 replay passed with real Store hooks, Kit reply readers and openRegularFile. Fixed a fixture error where selecting an unchanged source and ID produced no second Look, as intended. The replay now verifies each explicit change starts exactly one simulated Look.
  - A held read was rejected after leaving and returning to the same offer and another after replacing the active directory before Refresh. Rechecking with distinct higher-entropy PNGs and a second refresh.
- 2026-12-23T20:30Z The alternate names in both existing XML samples are ID.desktop.png. The same ID.png path at the same size is claimed by different branches for one aarch64 ID and two x86_64 IDs. The trial withholds a contested size and refuses mismatched or remote references. OS should confirm alias and collision behavior before enabling them.
  - With c2c449a1d, Linux arm64 and generated catalogs, the main source had 5,415 records. One page icon took median 0.287 ms and p95 0.308 ms. The visible 24 took 3.267 and 3.999 ms, two at once. Thirty rounds on memory storage include byte verification, excluding XML reading, image decoding and drawing.
  - All 785 opened PNGs closed. A branch and commit change during catalog replacement, a lost refresh reply, a missing variant, links and stale completions were covered. Existing Kit file access sufficed here. T669 publication, T516 signed Store access, helper decoding, real refresh and installed performance remain to verify. T892, T893 and T1003 stay open.
- 2026-12-23T20:30Z checked: Demonstrate a match by source and bundle with a different branch of the same ID, another source and a changed catalog. Check missing and ambiguous icons, an unavailable local variant and a reference that would require the network. No fetching or permanent caching.
- 2026-12-23T20:30Z checked: Measure work for one page and a visible group against a large generated catalog. Keep stale answers out of a refreshed page. Record what a real package still needs, separately from the controlled trial.
- 2026-12-23T20:30Z blocked: Awaiting Apps review of the controlled trial and delivery findings.
- 2026-12-23T20:30Z unblocked: Reviewed both architecture counts, the generated offer changes and the measured reads. The Store must retain size, scale and conflicting names in its reader.
- 2026-12-23T20:30Z done

## Result

The generated Store trial closed all 785 successful PNG reads. Reading and checking 24 icons in memory took a median 3.27 ms before decoding or drawing.

Two branches claimed the same icon path for one app ID on arm64 and two on x86_64. The trial withheld ambiguous icons. Confirm the published names with OS before relying on them.
