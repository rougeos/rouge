---
id: T1033
title: Store — Read the visible local icons while search results change
status: done
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:50Z
parent: T508
---

## Goal

T1028 can match a published PNG to an offer. T1023 timed reading the bytes but left out the image decoder. Check how quickly the Store can actually show the first page and how much work continues after a search or source change.

Use generated local data and existing Kit picture APIs. Keep delivery, persistent caching and the visual design separate.

## Done when

- [x] Exercise the actual T1028 lookup and a real Linux PNG decode, including a fallback size, a contested name, a missing file and a changed source. Check that a late reply cannot put an icon on the wrong result.
- [x] Measure first and last icon for 24 visible results, resource use and cancellation during rapid result changes. Separate direct helper cost from any simulated or hosted sandbox work. Record which Kit or OS work is still needed.

## Log

- 2026-12-23T20:44Z started
- 2026-12-23T20:45Z Verified the joint Store sources at ed937edfb match T1028. Checking availability of the Linux library decoder and its PNG loader separately from the JPEG and PDF helpers.
- 2026-12-23T20:47Z The existing helper had only JPEG and page decoders. Built just the missing library and loader from ed937edfb in a locked, network-isolated arm64 guest with frozen libc 0.2.192 and system Rust 1.100.0. Existing glycin 2.1.5 runtime libraries and loaders needed no installs. The build tmpfs is gone.
- 2026-12-23T20:48Z checked: Exercise the actual T1028 lookup and a real Linux PNG decode, including a fallback size, a contested name, a missing file and a changed source. Check that a late reply cannot put an icon on the wrong result.
- 2026-12-23T20:48Z Pilot confirmed native PNG pixels through public Kit calls and T1028. The missing 128 leaf fell back to its eligible 64, missing both launched no helper, and a 64 collision kept only the uncontested 128. Four already decoded answers were released after source or offer replacement, stale List and a same-path catalog swap.
- 2026-12-23T20:49Z 20 alternating direct Linux arm64 rounds over 5,400 prepared IDs. First and last of 24 at one reader took median 6.54 and 157.93 ms. At two, 7.53 and 97.44 ms, last p95 131.33 ms. One 128px page took median 7.11 ms.
  - Direct per-icon spawn through close medians were 5.69 and 6.66 ms. No Flatpak or display estimate. Verify installed catalog and T1016 delivery together once the reader supplies cached declarations. No extra OS or Kit method needed in the direct trial.
- 2026-12-23T20:49Z Five late native images discarded, including search replacement. Twelve two-read cancellations drained in median 0.29 ms. Four rapid intents began only first and last. All 1,063 direct helpers and files closed, 1,037 images released. Peak held pixels 384 KiB, descriptors 22 before and after. Replay and hashes ready for Apps review.
- 2026-12-23T20:49Z checked: Measure first and last icon for 24 visible results, resource use and cancellation during rapid result changes. Separate direct helper cost from any simulated or hosted sandbox work. Record which Kit or OS work is still needed.
- 2026-12-23T20:49Z blocked: Waiting for Apps review of the offline evidence.
- 2026-12-23T20:50Z done

## Result

Reviewed the saved hashes and 20 alternating rounds with native decoding. Two readers finished the 24 visible icons in a median 97.44 ms. A 128 pixel app page icon took 7.11 ms. Five obsolete replies were released and all 1,063 helper processes and files closed.

The trial used prepared listings and local generated PNGs. The packaged reader, signed catalog access and actual display time remain open.
