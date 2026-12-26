---
id: T1700
title: Store — Compare catalog readers with the same listing details
status: done
owner: Store catalog agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:10Z
parent: T1003
---

## Goal

T1003 compared the system AppStream library with a small streaming reader. The latter omitted details. Compare the same fields on both before deciding what the signed Store needs.

Use generated local catalogs and an isolated prototype. Preserve the existing source and branch matcher. Keep T1697’s index work separate.

## Done when

- [x] Compare publisher, category IDs, typed icons with sizes and scale, localized descriptions and the existing common fields. Check missing values and locale fallback. Record disagreements without treating either reader as a reference for every choice.
- [x] Measure peak memory and time for the same generated input and output. Report the cost of maintaining the extra code, library versions and limits of the comparison. Keep packaging open.

## Log

- 2026-12-26T15:02Z started: Comparing identical generated catalogs and listing fields in private copies of both T1003 readers. Keeping the Store matcher unchanged and index work separate.
- 2026-12-26T15:03Z Extended the private copy of T989 with publisher, category IDs, typed icons, and localized description fragments. Its offline build uses the original Cargo lock. The AppStream 1.1.3 driver, Store matcher, and full generated gzip are unchanged from T1003. Testing exact output parity before timing.
- 2026-12-26T15:05Z The first full-source run matched T1003’s archived AppStream output byte for byte. Small fixtures distinguish locale fallback, missing component IDs and conflicting publisher tags. A cached icon declaration with a parent path came back as only a leaf from the library. Checking what the unchanged Store matcher accepts before measuring.
- 2026-12-26T15:06Z On the generated 54,441,569-byte XML, both readers emitted identical 3,323,073 bytes for 3,428 listings. Six balanced runs gave medians of 61.5 ms and 1,918 KiB peak for streaming, 163.9 ms and 270,750 KiB for AppStream 1.1.3.
  - Twenty of 29 small catalogs matched exactly, two differed only in line breaks. Other differences involved locale spelling, a missing ID, contradictory publisher tags and a non-leaf icon. The existing Store matcher accepted the leaf returned by AppStream’s name getter and rejected the original declaration. No icon files were read.
- 2026-12-26T15:06Z checked: Compare publisher, category IDs, typed icons with sizes and scale, localized descriptions and the existing common fields. Check missing values and locale fallback. Record disagreements without treating either reader as a reference for every choice.
- 2026-12-26T15:07Z The extension adds 89 net lines with the same Rust dependencies. The unchanged C adapter delegates more of the format to AppStream. The pilot caught mixed developer names and nested language handling in the new stream code.
  - Offline replay and report are in build/t1700. Run bash build/t1700/run measure. This measures isolated arm64 Linux children with warm file caches. The OS pin 1.1.6, real public catalogs, both target processors and combined importer memory remain open. No packaging decision.
- 2026-12-26T15:07Z checked: Measure peak memory and time for the same generated input and output. Report the cost of maintaining the extra code, library versions and limits of the comparison. Keep packaging open.
- 2026-12-26T15:09Z I verified the recorded inputs and repeated the six-order check offline. The 3,428 listings matched byte for byte. Median reader time varied with load. Streaming took 41 ms here and 61 ms previously. The library took 110 and 164 ms. Reader memory stayed close to 2 MiB and 264 MiB. The importer is separate.
- 2026-12-26T15:10Z done

## Result

Compared equivalent fields and recorded the remaining disagreements. Packaging stays open on T1003 pending representative input and the image’s version of the library.
