---
id: T080
title: Scrolling: a native Mac list's physics become the default
status: done
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-22T00:16Z
parent: T020
---

## Goal

The owner chose list D in the canvas (T020, 2026-12-17): our own scrolling with the glide, the stretch under the fingers and the return to the edge of a native Mac list.

Today it is a candidate mode.

It becomes the scrolling of every scrolling element on every platform;

the modes that lean on the system's momentum are removed;

the launch (the weakest number) is checked again against the recordings of the native list the owner scrolled beside ours.

## Choice

Scrolling as a native Mac list is the default everywhere and in your canvas.
One choice is left, on the entry Scrolling / "Glide and stretch": how hard a flick launches the glide.
As you chose it, a flick carries about 2.5 times as far as in a native list (median of your 22 recorded native flicks; a single flick can be nearer 1.6).
Fitted, it matches the native list's distance within about 1%.
Which is the default?

1. As I chose it: the livelier launch stays
2. Fitted to a native list: the same distance as a Mac list

## Answer

- 2026-12-18T01:26Z option 2: Fitted to a native list: the same distance as a Mac list

## Done when

- [x] Every scrolling element uses it by default on macOS and Linux, wheel behavior on macOS unchanged; the checks that held the old default now hold this one.
- [x] The launch fitted or confirmed against the native-list recordings, with the numbers.
- [x] The compare entry retired or reduced, the notes updated.
- [ ] Checked by the coordinator and on main; the owner confirms the feel in the canvas.

## Log

- 2026-12-17T21:33Z started
- 2026-12-17T21:42Z Item 1 committed: MacList is the core's default on every platform, the macOS wheel line (10 pt, at once) carried over; scroll_trace follows the default.
  - Baseline scroll-replay with classic passes (9/9) on the build machine.
- 2026-12-17T21:42Z Launch, from the native list's own recordings (4 sessions, 22 flicks whose glide it drew; the cubic fits every one within 0.13 to 0.68 pt rms, one 1.48):
  - its launch is 0.51 (p10 0.42, p90 0.55) of the documented average with the newest movement weighted 0.8, i.e. our list D launched about twice as fast as the native list.
  - With the newest weighted 0.2 instead (0.8 to the old value), native/average is 1.00 (p10 0.99, p90 1.04, min 0.96, max 1.16; sd of log 0.037 against 0.18).
  - Control: the same fit on our list D's glides in the owner's canvas recordings gives 1.0 to 1.1 of the 0.8 average, as built. The reading of the code had the weight reversed.
- 2026-12-17T21:45Z Item 2 committed: modes system-glide and platform (lists B, C), the scrolling request, KIT_PLATFORM_SCROLLING, the recorder's mode lines, SCROLL_MODE and the classic physics (list A) removed;
  - canvas entry reduced to 'Glide and stretch' (long and short list). kit-core tests pass, scroll_trace builds, typecheck passes.
- 2026-12-17T21:49Z Item 4 committed: the launch weight 0.2 (newest movement) in place of 0.8; native/average 1.00 (p10 0.99, p90 1.04) against 0.51;
  - replayed, our glide follows the native list's drawn path within a median 0.5% of its travel (36% before). mac_list flick formula check passes (16/16, 0.02 pt).
  - Caveat to report: the VM's scripted ramps (glide-into-top) launched AppKit faster than even the 0.8 average, so the two data sets disagree; the real trackpad is taken as the reference.
- 2026-12-17T22:00Z Items 3 and 5 committed and kit/t080 pushed.
  - Local (build machine): scroll-replay 8/9 (native-flicks: median rms 0.48% of the native path; glide-into-top re-based to our glide reaching the top at AppKit's 924 pt/s: stretch 8.56 vs 8),
  - mac-list headless 24/24. regrab-bounce FAILS by 0.38 pt beyond tolerance after the second release (AppKit's stretch grows after a lift following a pause; ours returns at once):
  - a renderer-level difference, left failing, not loosened.
  - The canvas checks could not run locally (the session's input tools exited); waiting on CI for them.
- 2026-12-17T22:22Z checked: The launch fitted or confirmed against the native-list recordings, with the numbers.
- 2026-12-17T22:22Z checked: The compare entry retired or reduced, the notes updated.
- 2026-12-17T22:22Z CI run 50167903728 (kit/t080 at 4dd4d41): build, unit, behaviour, pictures pass on arm64 and x86_64;
  - conformance 185 PASS and 1 FAIL on each: scroll.replay.regrab-bounce (ours -6.12 where AppKit drew -7 after the second release; 0.38 pt beyond the half point).
  - All other scrolling checks pass, including canvas.scroll-record, scroll.mac-list.drawn (short list's stretch 52.7 vs formula 52.6 for its 196 pt height), native-flicks, glide-into-top, scroll-bar.*, bounce.always*.
  - Item 1 of Done when stays open on regrab-bounce: it needs a renderer change (the speed a return starts with after a pause) or the coordinator's call. Delegated work finished; reporting.
- 2026-12-17T22:26Z coordinator: the agent's report read (run 50167903728: all green but scroll.replay.regrab-bounce on both architectures). Two things sent back.
  - The launch: fitted on the owner's 22 native flicks, the newest-movement weight 0.2 gives native/ours 1.00 (0.99 to 1.04), where 0.8, the value in the list D the owner chose, launched about twice as fast and glided about 2.5 times as far;
  - because that changes what the owner felt, the default stays as chosen and the fitted launch becomes a switch in the canvas for the owner to try, then a choice in the inbox. regrab-bounce: marked as a known difference with its numbers, the measurement as T098, not loosened.
  - The macOS branch of the change was never compiled: the coordinator type-checks it on the Mac before landing, and a macOS compile job for CI is T099.
- 2026-12-17T22:35Z Coordinator's three changes committed on kit/t080 (merged with origin/main rather than rebased, since the branch was already pushed):
  - d91a88d the launch switch (default back to the chosen launch, 0.8; GlideLaunch chosen|native, request op launch, a knob on Glide and stretch; native-flicks sets the fitted launch; scroll.launch.default added), 2421d41 regrab-bounce marked KNOWN (T098), 21fc4bb docs.
  - Local: scroll-replay 9 PASS + 1 KNOWN, scroll.launch.default PASS (one flick travels 495 pt by default and when chosen, 313 when native), mac-list headless 24/24, kit-core tests, typecheck, entry pictured at 2x light and 1x dark with the switch working.
- 2026-12-17T22:57Z CI run 50174352142 (kit/t080 at 21fc4bb) passed on arm64 and x86_64: conformance 188 PASS, 1 KNOWN (scroll.replay.regrab-bounce, T098), 0 FAIL on each;
  - scroll.launch.default, native-flicks (fitted launch), mac-list.drawn and scroll-record pass. The macOS branch was not compiled here; the coordinator type-checks it on the Mac.
- 2026-12-17T22:59Z Coordinator: the branch's eight commits stacked on the combined tree (kit/land24, run 50178380236 in progress) and type-checked for macOS on the Mac: cargo check of the native module passes (36 s, no new warning).
  - The launch stays as the owner chose it; the fitted launch is a switch on the Glide and stretch entry.
- 2026-12-17T23:47Z checked: Every scrolling element uses it by default on macOS and Linux, wheel behavior on macOS unchanged; the checks that held the old default now hold this one.
- 2026-12-17T23:47Z asked: Scrolling as a native Mac list is the default everywhere and in your canvas. One choice is left, on the entry Scrolling / "Glide and stretch": how hard a flick launches the glide.
  - As you chose it, a flick carries about 2.5 times as far as in a native list (median of your 22 recorded native flicks; a single flick can be nearer 1.6).
  - Fitted, it matches the native list's distance within about 1%. Which is the default?
  - (1: As I chose it: the livelier launch stays; 2: Fitted to a native list: the same distance as a Mac list)
- 2026-12-18T01:26Z answered: option 2 (Fitted to a native list: the same distance as a Mac list)
- 2026-12-18T01:26Z started
- 2026-12-18T01:26Z The owner answered in the app: option 2, the launch fitted to a native list (the same distance as a Mac list).
  - The scrolling agent makes it the default and keeps the owner's earlier launch as the switch on the Glide and stretch entry.
- 2026-12-18T01:27Z started
- 2026-12-18T01:27Z Owner chose the fitted launch: making it the default on kit/t080b (from origin/main 638a858); the earlier launch stays as the switch's other side.
- 2026-12-18T01:40Z kit/t080b pushed (d37b2ae fitted launch default, 882fd85 docs, merged with main for the new ci tool).
  - Local: native-flicks PASS with the default launch (distance ours/native median 1.006, 0.96 to 1.30; path rms median 0.48%),
  - scroll.launch.default PASS (default = fitted on all 22 flicks; first launch carries 2.47x median, 1.31 to 4.05), regrab-bounce KNOWN with unchanged numbers (-6.12 vs -7), mac-list headless 24/24, kit-core tests, typecheck.
  - Waiting on the workflow run.
- 2026-12-18T01:58Z Run 50203148066 (kit/t080b at 1467f87) passed: every job on arm64 and x86_64, macOS compile included;
  - conformance 188 PASS, 0 FAIL, 1 KNOWN (regrab-bounce, T098, unchanged numbers) on each. native-flicks with the default launch: distance ours/native median 1.006 (0.96 to 1.30);
  - scroll.launch.default PASS (first launch 2.47x median). Ready for the coordinator.
- 2026-12-18T01:58Z Coordinator: run 50203148066 on kit/t080b read (all 16 jobs passed, the macOS compile among them).
  - Stacked with the window lights' edge (T124) on main as kit/land29 for one run on the combined tree before landing.
- 2026-12-18T02:20Z Landed on main (333ab45) on run 50205580668, read by the coordinator (16 of 16 jobs passed):
  - the launch fitted to a native list is the default (our glide travels a median of 1.006 times the native list's distance over the owner's 22 recorded flicks, 0.96 to 1.30), the earlier launch a switch on the Glide and stretch entry.
  - The Mac module rebuilt (189 s) and the owner's canvas restarted healthy (135 entries, every file loaded). Left open for the owner: the feel under a real trackpad.
- 2026-12-22T00:16Z done

## Result

Closed after the board review of 2026-12-22.
Scrolling is a native Mac list's by default, with the launch fitted to the owner's recorded flicks, on main (333ab45 and what followed).
The owner chose the fitted launch on 2026-12-18 and has used it daily since; their later remarks on the feel became tasks of their own (two-way panning, T220; the stretch at an edge, T331; the lift after a pause, T098).
Scrolling on our own desktop is a different matter: T369.
