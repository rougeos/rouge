---
id: T1751
title: Settings — Follow sleep times on battery and when plugged in
status: in-progress
owner: Settings permissions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T18:22Z
parent: T498
---

## Goal

D430 provides separate idle sleep times for battery and mains power. T090 supplies the service to read and change them. Keep the lid and the shorter unattended wake rule separate.

Start with a private controller using the Settings service description and Kit’s followService. Keep every value exactly as supplied. A change to one duration must preserve the other, including a duration that is absent from the menu. Show Never when plugged in. The battery choice is open in T090.

Review the visible controls through T372 before checking the installed window.

## Done when

- [ ] Show the current values, a missing service and read-only access. Check the signed-in user’s authority to change either value. Preserve exact seconds, including unfamiliar durations.
- [ ] Check an update from a second window before and during a change, a refusal and an uncertain reply. Avoid overwriting a newer value or repeating a save after a lost reply.
- [ ] After review, verify the installed Settings window against the system service. Confirm both power sources and a computer with no battery.

## Log

- 2026-12-26T18:14Z Reviewed the T090 interface at 6a9e92481 with Kit. Its current save writes the pair. A second administrator could change the other duration between a Watch and a save.
  - Asked OS how to avoid changing a newer value and how to check the current session’s ability to change either duration.
- 2026-12-26T18:15Z OS accepted both changes for the next revision. GetTimes and Watch will report whether the caller can edit. SetTimes will accept just the duration being changed and leave the other alone.
  - Wait for the actual field names before connecting the reader. Never on battery is still open.
- 2026-12-26T18:21Z started: Prepare the controller independently of the revised service fields. Check changes to one duration while the other changes elsewhere and whether an uncertain write is ever sent again.
- 2026-12-26T18:22Z The published interface at 6a9e92481 still writes both durations and does not report edit authority. It accepts whole seconds from 180 to 86,400 and zero only for mains. Starting with a private domain model of the two promised changes. Checking silence on the Watch against Kit’s timeout.
- 2026-12-26T18:22Z Watch at this revision sends only changed readings. Kit’s isSubscription flag keeps a quiet stream valid after the initial answer. Using the existing Settings pattern of one shared watch for mounted readers and a fresh observation after a write. A late reply from a retired visit must not enable its controls.
