---
id: T1093
title: Files — Isolate the slower first frame on the image
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-24T04:40Z
parent: T117
---

## Goal

The 40 alternating starts in the T704 G8 report took a median 197.7 ms on the candidate and 157.2 ms on the older image. The limit is 1.10 times the earlier median. Identify which measured part of launch grew and whether the existing evidence supports a Files change.

Read the app, Kit, and test timing boundaries. Compare Kit T766 and T1061 before attributing time to the renderer or compositor. Keep the first useful listing on the first visible frame.

## Done when

- [x] Reconstruct the same-run comparison from the saved G8 results. Give the distributions, paired differences and the meaning of each timestamp. Identify what the test cannot measure.
- [x] Check what changed in the Files startup path and which explanation the measurements support. Give a bounded comparison to isolate the remaining cause, with no image change. Route any dependency and keep image and physical display checks separate.

## Log

- 2026-12-23T22:53Z started
- 2026-12-23T22:55Z The guest alternates order every turn and preserves paired first-frame samples, but reduces each other step to a median. Both Kit pins emit first-frame from after_presented. The newer claimed field is a local bus interval. Checking per-turn order effects, the actual Wayland feedback route, and changes in the first content.
- 2026-12-23T22:57Z Reconstructed all 40 pairs. Median paired difference +35.25 ms. The candidate was slower in 19 of 20 pairs in each order. The reported 40.5 ms median difference includes +4.4 ms to the first nonempty tree. The 36.1 ms remainder is arithmetic on medians, with no individual stage intervals left.
  - The prior and candidate clients differ in window material. Both normally ask for Wayland feedback. The same compositor served both sides and receives a first-frame material request only from the newer unified window. T1061 measurements support testing material first, without assigning that time to blur from this report alone.
- 2026-12-23T22:58Z Both source and numbers replayed exactly. No specific Files delay is identified. T766 is present and T590 release was within 0.1 ms by medians. T1061 measured Files with material at 30–42 ms from submit to feedback versus 4 ms without on other x86 runners.
  - Proposed for OS T704 on the existing TEST image, 12 alternating material pairs with one unchanged client, retained per-start times and global blur counts. Kit can then separate submission from feedback as needed. Retain the T703 useful-row check and separate physical display trial. Evidence and commands are in build/t1093.
- 2026-12-23T22:58Z checked: Reconstruct the same-run comparison from the saved G8 results. Give the distributions, paired differences and the meaning of each timestamp. Identify what the test cannot measure.
- 2026-12-23T22:58Z checked: Check what changed in the Files startup path and which explanation the measurements support. Give a bounded comparison to isolate the remaining cause, with no image change. Route any dependency and keep image and physical display checks separate.
- 2026-12-23T22:58Z blocked: Waiting for Apps review and coordination of the proposed comparison with OS T704 and Kit T1061.
- 2026-12-23T22:59Z done
- 2026-12-23T23:01Z Kit already compared material on and off in T1061. The next useful check is G8 with the sixth Kit tree, including its faster blur. T704 records this follow-up.
- 2026-12-24T04:40Z OS measured the first frame again in T704. On the PC with its graphics card the median across 40 alternating starts per image was 95.0 ms versus 89.9 ms, a 6% increase. The earlier 26% result used a machine without a graphics card.
  - Two later image comparisons in T1110 measured 142.1 versus 138.8 ms and 155.5 versus 150.4 ms. Both are within the 10% limit. These are first frames, with no isolated app delay or first usable listing measurement.

## Result

The candidate was slower in 38 of 40 paired launches. The median paired difference was 35.25 ms. The 40.5 ms difference between reported medians includes 4.4 ms up to first commit. The remaining 36.1 ms comes from subtracting medians. The report discarded the individual intervals.

Reproduced the results and checked both presentation paths. The app itself has no isolated delay in these measurements. Sent OS and Kit the comparison to run with the same client and window material on and off. Keep the first useful listing, the official image check and the physical display trial.
