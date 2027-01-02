---
id: T3197
title: Touchpad 5c: taps, clicks, palms, thumbs and typing
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T09:06Z
parent: T3194
---

## Goal

The library tells what a person means from what only touches the pad.

- Clicks, taps, tap and drag, by the settings there are today
- A palm or a resting thumb is left out, by its size, its place and how it moves
- While somebody types, and with the lid closed, the pad does nothing

Follows the library's core. Design: desktop/compositor/docs/proposals/touchpad.md, sections 6.1 and 6.3.

## Done when

- [x] Clicks by the number of fingers, taps with one, two and three, and tap and drag follow today's settings, by traces
- [x] A palm that rests and a thumb that holds the button move nothing and click nothing, by traces
- [x] Typing and a closed lid keep the pad still, and a stroke begun after typing works at once

## Log

- 2027-01-02T08:05Z started
- 2027-01-02T08:05Z Read the core and the brief. Order of the work: clicks, taps and tap and drag, palms and thumbs, typing and the lid; a commit each, each rule's check seen to fail first.
- 2027-01-02T08:08Z Design settled before writing. Clicks: a pressed pad only drags, by the finger that went farthest. Taps: at the lift; a touch that stops a glide does not click. Contacts: a palm the pad marks or sizes is out for good; one begun at a side edge, low by a resting thumb, or while typing is held back and comes back if it moves. Typing needs the compositor to say whether a key types text.
- 2027-01-02T08:21Z All four parts written and pushed (clicks, taps, palms and thumbs, typing and lid). First hosted runs found a build error and two old checks to follow; now fixing and checking on arm64.
- 2027-01-02T08:54Z Finished and ready for review at c1e859b773 on kit/t3197-pad-taps.
  - Tests and clippy pass on arm64 (runs 53272909691, 53274526284), x86_64 (53272901336, 53274532315) and macOS (53272904386), with the same event hash on all three.
  - The whole workspace, the recorder included, builds, tests and passes clippy on both Linux processors.
  - 31 rules broken on purpose, one at a time: each made a check fail (run 53272896441).
  - Only the head is good: some earlier commits of the branch do not build or have failing checks.
  - The compositor's replay check was not run; the trace and replay tools are unchanged.
  - No hand has felt it and no real pad has fed it.
- 2027-01-02T08:54Z checked: Clicks by the number of fingers, taps with one, two and three, and tap and drag follow today's settings, by traces
- 2027-01-02T08:54Z checked: A palm that rests and a thumb that holds the button move nothing and click nothing, by traces
- 2027-01-02T08:54Z checked: Typing and a closed lid keep the pad still, and a stroke begun after typing works at once
- 2027-01-02T08:55Z Read by the coordinator (c1e859b773): accepted, with one change first. With tap to click on, one finger waited up to 180 ms before a small movement counted; it must move the pointer at once, and a touch may still become a tap. Two and three fingers keep the wait, so that a two-finger click does not scroll.
  - For the trial by hand (T3198): both values, the edges, the thumb's area, and 400 ms after typing.
- 2027-01-02T09:06Z The coordinator's changes are in at 746ddf661890 on kit/t3197-pad-taps.
  - One finger no longer waits for a tap. A tap may now move the pointer by less than its wobble. Two and three fingers wait as before, by a value of their own.
  - The README and the touchpad proposal name the GPL-3.0-only licence; the framework's use of the glide crate is noted there as open.
  - Both new checks were seen to fail on the old code (run 53275033516).
  - Tests and clippy pass on arm64 (runs 53275654268, 53275668799), x86_64 (53275660415, 53275674207) and macOS (53275663406). New event hash on all three: 0x2185597289ac1f0d.
  - The rules were not broken one by one again; that was done at c1e859b773.
- 2027-01-02T09:06Z Accepted by the coordinator at 746ddf6618: one finger moves the pointer at once and may still tap; two and three fingers wait. Tests and clippy pass on arm64, x86_64 and macOS, with the same events on all three.
  - It lands with the joining step (T3198), squashed.
