---
id: T3196
title: Touchpad 5b: the library's core: contacts, the pointer and scrolling both ways
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T08:04Z
parent: T3194
---

## Goal

Our touchpad library makes a pointer, scrolling and gestures from the fingers on the pad.

- It follows each contact, decides what the fingers are doing, and moves the pointer with our own curve
- Two fingers scroll both ways at once. The stock library holds a stroke to one side until it has moved several millimeters, which is what makes a canvas feel stuck
- It is plain arithmetic: no device, no clock and no compositor, so a recorded trace gives the same answer everywhere

Design: desktop/compositor/docs/proposals/touchpad.md, sections 6.2 to 6.4. Taps, clicks and palms are a piece of their own.

## Done when

- [x] The same trace gives the same events, to the bit, on both processors and on a Mac
- [x] Two fingers moving diagonally scroll diagonally from the first step, with no side held, by traces at several angles
- [x] The first contact after a lift says so on its own frame, so that a glide stops there
- [x] Pointer, scroll, pinch, swipe with three and four fingers and hold each begin, go on and end cleanly as fingers are added and lifted

## Log

- 2027-01-02T07:22Z started
- 2027-01-02T07:25Z Pushed the interface's types with a stub on kit/t3196-pad-core, for the compositor's side to build to: crate desktop/touchpad/pad. Description is the trace's Header; the crate re-exports Header, Frame, Contact and Button.
- 2027-01-02T07:29Z Change of scope from the owner, taken in: every touchpad with the capabilities, built in or USB or Bluetooth. Shape change for the compositor's side (T3195): Description is now a struct { header: Header, is_built_in: bool }, header.msc saying whether the pad has its own clock. One Pad per device. Event.t is now the pad's own time or a smoothed one, and may differ by up to 50 ms from the frame's. A Scroll may have 0 on one axis: that is no lift, ScrollLifted is. Core written and pushed; the first hosted checks are running.
- 2027-01-02T07:31Z Coordinator's change taken in: Event is now { t, even, what }. t is the frame's arrival (or a hold's due time), never decreasing and never ahead of what made it; even is the smoothed time, for speed only. Supersedes the 50 ms note above. Pushed to kit/t3196-pad-core.
- 2027-01-02T07:45Z The core's tests and clippy pass on arm64 (run 53267500037): 36 tests of the crate and the trace's. The golden hash of the events was the same on arm64, x86_64 and macOS (runs 53267069320, 53267074571, 53267077180). A frame takes under 0.5 us at the 99th percentile. Running x86_64 and macOS once more at the last commit.
- 2027-01-02T07:46Z Correction of the count above: 27 tests of the crate and 11 of the trace's, 38 in all. The x86_64 and macOS runs at the last commit (3112b76d4e) are still going; one watcher on them.
- 2027-01-02T07:49Z checked: The same trace gives the same events, to the bit, on both processors and on a Mac
- 2027-01-02T07:49Z checked: Two fingers moving diagonally scroll diagonally from the first step, with no side held, by traces at several angles
- 2027-01-02T07:49Z checked: The first contact after a lift says so on its own frame, so that a glide stops there
- 2027-01-02T07:49Z checked: Pointer, scroll, pinch, swipe with three and four fingers and hold each begin, go on and end cleanly as fingers are added and lifted
- 2027-01-02T07:49Z Finished and ready for the coordinator's review: 3112b76d4e on kit/t3196-pad-core. Tests and clippy pass at that commit on x86_64 (run 53267912811) and macOS (53267916287); arm64 passed as run 53267500037. The event hash is the same on all three. No hand has felt it, no real pad has fed it, and it is not yet joined to the compositor.
- 2027-01-02T07:50Z Read by the coordinator at 3112b76d4e: accepted, with two changes first.
  - A scroll that ends because one more finger lands must not start a glide.
  - The finger left after a scroll moves the pointer again after about a tenth of a second; today it does nothing until it lifts.
  - Checks green on arm64, x86_64 and macOS. Not felt by a hand yet.
- 2027-01-02T07:51Z Coordinator's two changes: checks written and pushed with ScrollLifted { is_cancelled } still always false and no rest for a left-over finger, to see them fail (run 53268584247).
- 2027-01-02T07:57Z Both changes are in at 9f001940be. Seen to fail first: the late-finger, left-over and cancel checks (run 53268584247), and the rest's property rule with the rest set to 0 (run 53268873878). Three systems running now.
- 2027-01-02T08:04Z At 591165398e tests (29 of the crate, 11 of the trace's) and clippy pass on arm64 (run 53269468202), x86_64 (53269477124) and macOS (53269481948), with the same event hash on all three. Ready for the coordinator to close.
- 2027-01-02T08:04Z Both changes are in at 591165398e and read by the coordinator; checks pass on arm64, x86_64 and macOS (runs 53269468202, 53269477124, 53269481948), each seen to fail on the old code.
  - Complete as a part. It reaches main with the join (T3198), and the taps and palms (T3197) are built on it now.
