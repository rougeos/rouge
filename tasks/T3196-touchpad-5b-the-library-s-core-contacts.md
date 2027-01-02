---
id: T3196
title: Touchpad 5b: the library's core: contacts, the pointer and scrolling both ways
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T07:46Z
parent: T3194
---

## Goal

Our touchpad library makes a pointer, scrolling and gestures from the fingers on the pad.

- It follows each contact, decides what the fingers are doing, and moves the pointer with our own curve
- Two fingers scroll both ways at once. The stock library holds a stroke to one side until it has moved several millimeters, which is what makes a canvas feel stuck
- It is plain arithmetic: no device, no clock and no compositor, so a recorded trace gives the same answer everywhere

Design: desktop/compositor/docs/proposals/touchpad.md, sections 6.2 to 6.4. Taps, clicks and palms are a piece of their own.

## Done when

- [ ] The same trace gives the same events, to the bit, on both processors and on a Mac
- [ ] Two fingers moving diagonally scroll diagonally from the first step, with no side held, by traces at several angles
- [ ] The first contact after a lift says so on its own frame, so that a glide stops there
- [ ] Pointer, scroll, pinch, swipe with three and four fingers and hold each begin, go on and end cleanly as fingers are added and lifted

## Log

- 2027-01-02T07:22Z started
- 2027-01-02T07:25Z Pushed the interface's types with a stub on kit/t3196-pad-core, for the compositor's side to build to: crate desktop/touchpad/pad. Description is the trace's Header; the crate re-exports Header, Frame, Contact and Button.
- 2027-01-02T07:29Z Change of scope from the owner, taken in: every touchpad with the capabilities, built in or USB or Bluetooth. Shape change for the compositor's side (T3195): Description is now a struct { header: Header, is_built_in: bool }, header.msc saying whether the pad has its own clock. One Pad per device. Event.t is now the pad's own time or a smoothed one, and may differ by up to 50 ms from the frame's. A Scroll may have 0 on one axis: that is no lift, ScrollLifted is. Core written and pushed; the first hosted checks are running.
- 2027-01-02T07:31Z Coordinator's change taken in: Event is now { t, even, what }. t is the frame's arrival (or a hold's due time), never decreasing and never ahead of what made it; even is the smoothed time, for speed only. Supersedes the 50 ms note above. Pushed to kit/t3196-pad-core.
- 2027-01-02T07:45Z The core's tests and clippy pass on arm64 (run 53267500037): 36 tests of the crate and the trace's. The golden hash of the events was the same on arm64, x86_64 and macOS (runs 53267069320, 53267074571, 53267077180). A frame takes under 0.5 us at the 99th percentile. Running x86_64 and macOS once more at the last commit.
- 2027-01-02T07:46Z Correction of the count above: 27 tests of the crate and 11 of the trace's, 38 in all. The x86_64 and macOS runs at the last commit (3112b76d4e) are still going; one watcher on them.
