---
id: T1982
title: Software — Measure retained icon work after changing pages and closing windows
status: done
owner: Software memory reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T06:42Z
parent: T508
---

## Goal

Revisit the visible icon reader in Software with a changing source, overlapping windows and delayed replies. Earlier trials measured native reads and a catalog exchange (T1033, T1063). Measure how much work and how many decoded images the current controller retains as a person changes views.

Use generated listings and counted stand-ins. Keep the registered design and real catalogs untouched.

## Done when

- [x] Measure active and obsolete work, peak live images and releases across rapid page changes, a source change and closing one window while another remains open.
- [x] Recheck a late completion after both windows close. Separate measured controller retention from any estimate of native memory. Record a replay and a targeted remedy if the trial identifies a fault.

## Log

- 2026-12-27T06:36Z started: Trace the current Software icon controller with generated listings and counted images. Compare overlapping owners, obsolete work and delayed completions.
- 2026-12-27T06:37Z The two-read limit in useStoreIcons belongs to each mounted controller. A cancelled read holds a slot until it settles.
  - Existing tests cover overlap with the same listing objects. The SQLite search path constructs fresh objects on a page change. I will compare both paths with identical generated offers.
- 2026-12-27T06:38Z First pass used generated rows with both the prepared catalog and Software’s real in-memory SQLite index. Moving 12 rows then searching for the same visible IDs cost 37 reads with stable objects and 73 through the index, including the same open app. Every image was released.
  - The memory check paused the window replay before starting. I will review the scenarios and repeat under normal pressure.
- 2026-12-27T06:40Z The full replay passed under normal pressure. With two windows on 24 results and one open page each, the peak was 50 image handles and four unsettled reads. Four rapid changes in one window left two obsolete reads there, while its peer loaded all 25 images.
  - Closing the first window released its 23 handles immediately and left all 25 in the other untouched. Closing both left zero held and four obsolete reads. Every late delivery was released once, with no further reads.
  - Three successive mounts before any reply left six cancelled reads. The two-read limit is per mount. This measures controller ownership with delayed stand-ins only.
- 2026-12-27T06:41Z Replay and notes are in build/t1982. Run bash build/t1982/replay under normal pressure. The coordinator repeated the two-window totals of 84 starts and releases for prepared rows and 108 for indexed ones. Replacing one source also dropped 12 unchanged images per window through the index.
  - Recommend retaining only loaded result images on an exact, still-current visible overlap. Keep fresh listing objects so a stale press cannot pass the new selection check. Keep source retirement and the open app’s offer checks. No product changes.
- 2026-12-27T06:42Z I repeated the prepared and indexed cases and reviewed the useStoreIndex and useStoreIcons implementations. The two-window trials released all 84 and 108 images respectively. Three successive mounts released all six late answers. No retained image remained. These counts are from the controllers with stand-ins, not a native memory measurement.
  - To avoid 36 extra reads in the overlap sample, try retaining only a ready image for the same visible listing, source and artwork. Keep row objects fresh so a delayed press cannot select the new result.
- 2026-12-27T06:42Z checked: Measure active and obsolete work, peak live images and releases across rapid page changes, a source change and closing one window while another remains open.
- 2026-12-27T06:42Z checked: Recheck a late completion after both windows close. Separate measured controller retention from any estimate of native memory. Record a replay and a targeted remedy if the trial identifies a fault.
- 2026-12-27T06:42Z done

## Result

Two windows held up to 50 images and four open requests. Closing them released the images, including late arrivals. Recreating listings in the search index cost 73 reads where the same visible rows took 37.
