---
id: T1023
title: Store — Check which local icon belongs to each offered build
status: in-progress
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:27Z
parent: T508
---

## Goal

The Store can continue with local artwork while the catalog reader and screenshot choices are open. Follow one catalog icon from a local source to the exact build on an app page. Use generated data and existing local fixtures only.

Compare the inputs the publisher and service provide with what the Store can actually read. Identify missing support in Kit or OS before adding any new public interface.

## Done when

- [ ] Demonstrate a match by source and bundle with a different branch of the same ID, another source and a changed catalog. Check missing and ambiguous icons, an unavailable local variant and a reference that would require the network. No fetching or permanent caching.
- [ ] Measure work for one page and a visible group against a large generated catalog. Keep stale answers out of a refreshed page. Record what a real package still needs, separately from the controlled trial.

## Log

- 2026-12-23T20:25Z started
- 2026-12-23T20:26Z The service contract gives an active catalog directory with 64 and 128 pixel PNGs by app ID. Look supplies branch and commit, with no icon or catalog revision. Kit packages SVG and metainfo, while the publisher still needs T669 to produce app-info and PNGs. Inspecting the existing public XML samples separately from generated image files.
- 2026-12-23T20:27Z Counted exact-architecture Flatpak app records in the existing public T516 XML samples. Of 3,061 aarch64 and 3,509 x86_64 records, 2,869 and 3,306 respectively declare ID.png at both 64 and 128 at scale one. Another 135 and 142 use a different cached name, while 57 and 61 declare none. The samples contain no PNG files. This is metadata coverage only.
