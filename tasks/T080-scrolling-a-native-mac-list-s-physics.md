---
id: T080
title: Scrolling: a native Mac list's physics become the default
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:00Z
parent: T020
---

## Goal

The owner chose list D in the canvas (T020, 2026-12-17): our own scrolling with the glide, the stretch under the fingers and the return to the edge of a native Mac list. Today it is a candidate mode. It becomes the scrolling of every scrolling element on every platform; the modes that lean on the system's momentum are removed; the launch (the weakest number) is checked again against the recordings of the native list the owner scrolled beside ours.

## Done when

- [ ] Every scrolling element uses it by default on macOS and Linux, wheel behavior on macOS unchanged; the checks that held the old default now hold this one.
- [ ] The launch fitted or confirmed against the native-list recordings, with the numbers.
- [ ] The compare entry retired or reduced, the notes updated.
- [ ] Checked by the coordinator and on main; the owner confirms the feel in the canvas.

## Log

- 2026-12-17T21:33Z started
- 2026-12-17T21:42Z Item 1 committed: MacList is the core's default on every platform, the macOS wheel line (10 pt, at once) carried over; scroll_trace follows the default. Baseline scroll-replay with classic passes (9/9) on the build machine.
- 2026-12-17T21:42Z Launch, from the native list's own recordings (4 sessions, 22 flicks whose glide it drew; the cubic fits every one within 0.13 to 0.68 pt rms, one 1.48): its launch is 0.51 (p10 0.42, p90 0.55) of the documented average with the newest movement weighted 0.8, i.e. our list D launched about twice as fast as the native list. With the newest weighted 0.2 instead (0.8 to the old value), native/average is 1.00 (p10 0.99, p90 1.04, min 0.96, max 1.16; sd of log 0.037 against 0.18). Control: the same fit on our list D's glides in the owner's canvas recordings gives 1.0 to 1.1 of the 0.8 average, as built. The reading of the code had the weight reversed.
- 2026-12-17T21:45Z Item 2 committed: modes system-glide and platform (lists B, C), the scrolling request, KIT_PLATFORM_SCROLLING, the recorder's mode lines, SCROLL_MODE and the classic physics (list A) removed; canvas entry reduced to 'Glide and stretch' (long and short list). kit-core tests pass, scroll_trace builds, typecheck passes.
- 2026-12-17T21:49Z Item 4 committed: the launch weight 0.2 (newest movement) in place of 0.8; native/average 1.00 (p10 0.99, p90 1.04) against 0.51; replayed, our glide follows the native list's drawn path within a median 0.5% of its travel (36% before). mac_list flick formula check passes (16/16, 0.02 pt). Caveat to report: the VM's scripted ramps (glide-into-top) launched AppKit faster than even the 0.8 average, so the two data sets disagree; the real trackpad is taken as the reference.
- 2026-12-17T22:00Z Items 3 and 5 committed and kit/t080 pushed. Local (build machine): scroll-replay 8/9 (native-flicks: median rms 0.48% of the native path; glide-into-top re-based to our glide reaching the top at AppKit's 924 pt/s: stretch 8.56 vs 8), mac-list headless 24/24. regrab-bounce FAILS by 0.38 pt beyond tolerance after the second release (AppKit's stretch grows after a lift following a pause; ours returns at once): a renderer-level difference, left failing, not loosened. The canvas checks could not run locally (the session's input tools exited); waiting on CI for them.
