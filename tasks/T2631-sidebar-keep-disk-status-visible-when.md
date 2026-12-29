---
id: T2631
title: Sidebar — Keep disk status visible when the full badge does not fit
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T15:02Z
parent: T2031
---

## Goal

In the image 27 trial, Studio and Archive were two volumes of one drive. Each row showed only its name at the usual width. A person could not tell they eject together or whether it was safe to unplug.

Reproduce in Sidebar with two rows named Studio and Archive. Give each the same word badge “QEMU HARDDISK · Safe to unplug”. At 296 points both badges disappear. At 320 points both are visible. T1974 drops a word badge as a whole.

T2032 approved the grouping when volumes share a drive or names repeat. A fixed short badge loses that information even when there is room. Files cannot tell which text fits across translations.

Consider letting the app provide a shorter badge for the shared control to use when it fits and the full version does not. For unique volume names that might be “Safe to unplug”. Repeated names still need a distinguishing device label. Keep the full spoken label at both widths. Coordinate the visual choice with T1974.

## Done when

- [ ] Review a shorter version for a word badge that cannot fit. Keep the full accessible name and the action inside the row.
- [ ] Compare the default 296-point Files sidebar and the wider 320-point sidebar with Studio and Archive. Cover identical volume names and a translated status. Rows without a shorter version keep the T1974 behavior.
- [ ] Tell Apps which shared control behavior or interface to use in Files.

## Log

- 2026-12-29T15:02Z Accepted by the coordinator: a row may give a shorter badge beside the whole one. The whole one is drawn where all of it fits, else the short one where that fits, else none (T1974). A reader is told the whole one each time. For the 74th build.
- 2026-12-29T15:02Z assigned: kit-coordinator
