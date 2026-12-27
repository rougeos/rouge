---
id: T2000
title: Software — Check what happens to icon reads after the window closes
status: done
owner: Software icon reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:47Z
parent: T1986
---

## Goal

T1982 and T1986 measured stand-in images. Check the real icon reader across repeated window closes and overlapping results, using generated icons only.

Distinguish work that stops on close from work that completes later. Check that one window can leave without affecting another.

## Done when

- [x] Trace the real reader and measure pending work, completions and releases through repeated closes. Identify any boundary that still requires a stand-in.
- [x] Review the evidence and decide whether a change is warranted before the next Software integration.

## Log

- 2026-12-27T07:41Z started: Trace the Software icon reader, then measure cancellation, completion and release across closes with generated icons.
- 2026-12-27T07:43Z The shipped hook requires an injected reader. There is no delivered reader in apps/app-store. Kit readPicture has no decoder outside Linux.
  - No full native input match for main or T1986 was cached. A previously matched module has identical file and pixel code. I will separate the public macOS result from a controlled helper trial using those native operations.
- 2026-12-27T07:45Z The first probe assumed a single icon size. Kit’s unsupported result on macOS made Software try both sizes, so I corrected the probe. Two rows made four public calls, all unsupported, with all files closed.
  - The controlled helper run canceled two active reads on one close. The other window kept its open page and loaded the new results. The queued path reached six outstanding reads with four helpers active. Six separately held late image replies were released.
- 2026-12-27T07:46Z Main drained all 31 files, 21 reopens and 19 test helpers, releasing 13 of 13 native images. T1986 reused one overlapping result and released 12 of 12.
  - Six real opens completed after three immediate closes. Each file closed without a helper start. The four-slot comparison used Kit’s actual queue with a generated helper, without Linux decoding or a portal.
  - Run bash build/t2000/replay, then repeat with candidate. The review notes distinguish canceled replies from completed late pictures.
- 2026-12-27T07:46Z checked: Trace the real reader and measure pending work, completions and releases through repeated closes. Identify any boundary that still requires a stand-in.
- 2026-12-27T07:47Z I reviewed the injected reader and repeated the five cases on each version. Every count matched. Both versions released the six delayed images without redrawing. Closing one window left the other window’s page and results intact.
  - This used a matching subset of the native module and a helper for generated pictures. The public Mac decoder returned unsupported. Measure an actual Linux deployment when Software has its reader.
- 2026-12-27T07:47Z checked: Review the evidence and decide whether a change is warranted before the next Software integration.
- 2026-12-27T07:47Z done

## Result

The original released 13 of 13 images. T1986 released 12 of 12 and avoided one overlapping read. No additional limit is warranted from this trial. The production adapter, Linux decoder and portal remain untested.
