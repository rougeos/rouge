---
id: T1823
title: Onboarding — Carry installer choices into the first computer setup
status: done
owner: Setup choices agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:58Z
parent: T497
---

## Goal

Compare what the installer can send with the suggestions now described on the OS T1757 branch. Connect the T1769 and T1821 examples to those formats in a private trial with generated choices.

The installer suggests a choice. Only a person reviewing it and the computer keeping it can complete the question. Keep the actual installer, settings, accounts and preview untouched.

## Done when

- [x] Check the public Answers shape on ae2218963 and version 1 suggestions with missing keys, false, plain variants, multiple layouts and UTC. Leave out personal data and free text. Distinguish the stick, installed computer and unrecognized launch modes.
- [x] Use Kit’s T1820 stand-in to compare a first visit with a restart after a partly finished edit. Check all three questions before the first account. Count requests and show that importing or restarting never writes. Keep accessibility choices separate from the review state.
- [x] Supply a replay and identify any mismatches for Kit and OS. State exactly where generated inputs replaced a real service, storage or a first frame.

## Log

- 2026-12-26T22:50Z started
- 2026-12-26T22:51Z Read the installer declaration, generated whole_answers example and OS setup document on ae2218963. Answers allows missing or null fields. A supplied keyboard requires both strings, including an empty variant. The installed v1 suggestions are separate and optional.
  - I will read the pinned declaration and generated literal as data only. A generated handoff will exercise the T1821 comparison against Kit 157040757 and its updated fake. No installer or system setting will run.
- 2026-12-26T22:54Z The first strict type check and eight generated Kit runs passed. Import, visits and reopening made no calls to save. Five explicit choices reached the recording helper. A late keyboard change invalidated the earlier review while language and time zone still agreed.
  - The full installer example retains de,us with an empty variant and explicit false contrast. A generated us,de,fr choice kept both empty positions around nodeadkeys. I will also exercise bare UTC through an explicit choice.
- 2026-12-26T22:54Z checked: Check the public Answers shape on ae2218963 and version 1 suggestions with missing keys, false, plain variants, multiple layouts and UTC. Leave out personal data and free text. Distinguish the stick, installed computer and unrecognized launch modes.
- 2026-12-26T22:55Z A generated accepted UTC reading exposed an Apps comparison error. The T1821 sample normalized that review to Etc/UTC on restart, reporting a difference from the same UTC still kept.
  - I will retain the exact accepted reading on restart in the private copy and keep Etc/UTC for an offered or sent choice. The Kit decoder permits a bare saved UTC. Whether it occurs on an image is untested.
- 2026-12-26T22:56Z Both final runs passed strict types and 11 isolated setup processes with identical evidence after the lock timing. Six deliberate requests reached the Kit recorder, zero on importing, visiting or reopening. A partly edited keyboard survived restart independently of any saved value. Accessibility changes were independent of the three comparisons.
  - The original UTC control still fails as expected. Preserving the accepted value fixes restart, and the request from a new bare UTC suggestion carries Etc/UTC.
- 2026-12-26T22:56Z checked: Use Kit’s T1820 stand-in to compare a first visit with a restart after a partly finished edit. Check all three questions before the first account. Count requests and show that importing or restarting never writes. Keep accessibility choices separate from the review state.
- 2026-12-26T22:56Z The private replay, negative control and evidence are in build/t1823. The installer requires a keyboard variant, while the installed filter can fill a missing raw one. Its output includes both strings. No new Kit hook was needed for the comparison.
  - The trial supplied the launch mode, suggestion projection, review history and generated service readings. The installed handoff, progress storage, accessibility before drawing and actual typing layout remain unverified.
- 2026-12-26T22:56Z checked: Supply a replay and identify any mismatches for Kit and OS. State exactly where generated inputs replaced a real service, storage or a first frame.
- 2026-12-26T22:58Z I checked the installer fields and the later setup description on 5e217e1b5. The suggestions are unchanged. My strict replay matched the recorded 11 cases. Restoring the earlier comparison reproduced the false UTC change on restart.
  - A new choice still sends Etc/UTC. Keep an explicitly accepted saved value exactly as read. This trial used generated inputs and Kit’s recording helper.
- 2026-12-26T22:58Z done

## Result

The trial preserved unfinished choices across processes. Six deliberate saves reached Kit. Importing, visiting and restarting sent none. A delayed write changed the keyboard alone.

The installed launcher, progress directory, first frame and actual typing layout still need checking. T497 remains in design review.
