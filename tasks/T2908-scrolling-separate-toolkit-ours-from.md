---
id: T2908
title: Scrolling: separate Toolkit::Ours from Unknown and calibrate GPUI (Sonora) scroll multiplier
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T271
---

## Goal

Separate Toolkit::Ours from Toolkit::Unknown in the compositor's toolkit classifier, and investigate/fix overly fast scrolling in GPUI apps (such as Sonora and Zed) on Linux/Wayland.

Owner, 2026-12-31 (M1 Air on Image 34):

Scrolling on the M1 Air feels off in the Sonora app. Can you check why? Is it a multiplier problem again?
Yes let's separate ours, and let's research gpui to see what multiplier they use. In Sonora, scroll was too fast, but still had inertia.

Scope:
1. Separate Toolkit::Ours (our own Kit apps, detected via kit_node_host.node in desktop/compositor/src/toolkit.rs) from Toolkit::Unknown so our own apps never share a classification bucket with unrecognized third-party toolkits.
2. Research GPUI's Linux/Wayland scroll handling (wl_pointer::axis / axis_discrete / axis_value120 / axis_stop) and inspect Sonora's real /proc/<pid>/maps and compositor toolkit classification to determine:
   - What Toolkit our compositor currently assigns Sonora (e.g. Unknown vs misclassified GTK3/GTK4/etc.)
   - Whether GPUI applies its own scroll multiplier (and/or its own inertia vs compositor glide)
3. Calibrate scroll handling/multiplier (and toolkit detection if GPUI can be reliably identified or if misclassification caused it) so GPUI apps like Sonora and Zed match Rouge's standard scroll distance and feel.

## Done when

- [x] Separate Toolkit::Ours from Toolkit::Unknown in desktop/compositor/src/toolkit.rs and glide.rs with unit tests.
- [ ] Research GPUI's Wayland scroll multiplier and measure Sonora's real toolkit classification, scroll distance per finger mm, and inertia source on Linux.
- [x] Calibrate GPUI / Sonora scroll speed and glide cleanly (with red-before-fix checks on both architectures) and verify on Linux.

## Log

- 2026-12-31T09:33Z assigned: t2908-toolkit-scroll
- 2026-12-31T09:33Z started
- 2026-12-31T09:35Z Cause, from reading the source of the latest Sonora release (0.55.2) and of the GPUI copy it pins (6dbe4a7); not yet run under our compositor.
  - The app's own GPUI multiplies a finger's scroll by 4.5 (our lists and most toolkits after correction: 1). Sonora 0.55.1 and Zed's GPUI use 3.0; Sonora raised it on 2026-12-21, released in 0.55.2.
  - The movement after the lift is the app's own: that GPUI copy coasts by itself on Wayland, on the 4.5x distance. Zed's GPUI has no coasting at all.
- 2026-12-31T10:02Z Built and checked: our own apps are now a class of their own, ours, apart from unknown; both get a finger's scroll as before. Compositor unit tests, clippy and the toolkit and glide steps pass on arm64 and x86_64; the new cases fail without the change.
  - Found on the way: an app of ours that had GTK 3 mapped by the way was taken for GTK 3, and a finger then moved it a fifth as far (13.4 for 60 in the check).
- 2026-12-31T10:20Z Measured under our compositor on arm64, with a small GPUI window built at Sonora 0.55.2's revision and at Zed's (finger strokes through the compositor's own scrolling; content points, ours in brackets):
  - slow stroke of 100: Sonora's GPUI 450, Zed's 300 (100)
  - flick of 360 at 3,000 a second: Sonora 5,611 in all, moving 3.3 s after the lift; Zed 1,080, no glide (1,042)
  - gentle flick of 72: Sonora 1,671; Zed 216 (152)
  - three wheel clicks: 234 in both, no glide
  - Both are taken for unknown: nothing of a toolkit is mapped (only the program itself and system libraries), so the compositor sends the scroll as it is and adds no glide. One inertia, Sonora's own.
- 2026-12-31T10:40Z checked: Separate Toolkit::Ours from Toolkit::Unknown in desktop/compositor/src/toolkit.rs and glide.rs with unit tests.
- 2026-12-31T10:40Z Done and measured on both processors; docs in desktop/compositor/docs/toolkits.md (GPUI). Sonora's release program: unknown, no toolkit library mapped or named; GPUI's source paths are in the program.
  - A class for GPUI is not built: no mapped file name tells it, and its factor differs by version (4.5 Sonora 0.55.2, 3.0 Zed). The choice goes to the coordinator.
- 2026-12-31T10:44Z The coordinator decided: GPUI apps get a class of their own, told by two of GPUI's own lines inside the program file, divided by 3 and glided by the desktop. A wheel is left as it is.
  - Built. The first window waits for nothing: the program is read on the side, and the new class counts from the next stroke. Checks and measurements are running on both processors.
- 2026-12-31T11:15Z checked: Calibrate GPUI / Sonora scroll speed and glide cleanly (with red-before-fix checks on both architectures) and verify on Linux.
- 2026-12-31T11:15Z GPUI apps now scroll close to ours, checked on both processors. For 100 points of a finger Zed's GPUI moves 100 (300 before) and Sonora 0.55.2 moves 150 (450 before). A hard flick goes 1,041 and 1,562 (1,080 and 5,611 before; ours 1,042), with one glide, ours. A wheel is as before.
  - The released Sonora is recognised on both. Reading the program delays no window and takes under 0.2 s for 117 MB even from a cold disk; no large non-GPUI program tried was mistaken for one.
  - Sonora is still 1.5 times ours because of its own number; asking its makers is the owner's call, and the row is in the compositor's list of changes to report.
  - Head 27d7634367 on kit/t2908-toolkit-scroll, for build 86. Left for the real laptop: how it feels.
- 2026-12-31T11:23Z Read by the coordinator and joined to the 86th build. Left: the build's whole runs, and how it feels on the laptop.
- 2026-12-31T11:50Z assigned: kit-coordinator
- 2026-12-31T11:50Z The work is finished and joined with the other pieces of the next desktop build (86). It waits for that build's full runs and its landing; no agent is at work on it.
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: how it feels on the laptop.
