---
id: T1751
title: Settings — Follow sleep times on battery and when plugged in
status: in-progress
owner: Settings permissions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T18:48Z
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
- 2026-12-26T18:24Z Private strict types and 20 mounted controller cases passed with generated observations. Starting at 183 and 1,951 seconds, independent pending changes to 997 on battery and Never on mains preserved both results in either order. Each request carried just one duration.
  - Read-only, disconnected and malformed readings exposed no change action. A fresh observation replaced an uncertain or refused result without repeating the request. The signed interface at 6a9e92481 still requires the pair, so this exercises the promised semantics only.
- 2026-12-26T18:25Z All 23 generated cases and strict types passed. Before a new reading arrives, an older paired save would reset a newer mains value from 901 to 1,865 seconds. Sending only the battery change preserved 901.
  - Two independent changes to the same duration racing before notification still have no conditional comparison. The model shows the last one applied. A received update retires earlier commands immediately. This distinction and the private replay are ready for review.
- 2026-12-26T18:25Z blocked: Waiting for T090 to publish edit authority and single-duration SetTimes. The current interface still requires both durations. Verify the revised fields through Kit before connecting Settings. Installed authority, T372 and hardware checks remain open.
- 2026-12-26T18:25Z My replay passed all 23 cases and strict types. The older paired save reset a newer mains value from 901 to 1,865 seconds in the generated comparison. Sending only the battery duration preserved 901. Two unseen saves to the same value still use the last one applied.
  - When T090 publishes the fields, also check reopen and closing the last reader with a quiet Watch. The current service checks for disconnected readers on an update or after 30 seconds.
- 2026-12-26T18:45Z unblocked: The T090 branch at 0d6eb6567 now supplies may_set on Watch and GetTimes. SetTimes accepts either duration. Exercise that exact interface privately through Kit before the system image is ready.
- 2026-12-26T18:45Z Reading the revised OS description and matching it to Kit’s actual subscription and call helpers. Extending the earlier private controller in a new folder, with all replies confined to generated local sockets.
- 2026-12-26T18:46Z The 0d6eb6567 image can report 1–604,800 seconds and zero on either source. SetTimes accepts 180–86,400 seconds and zero only on mains. Distinguishing valid readings from settable durations in the private copy.
  - At this revision Watch captures may_set when connecting, and the service polls for a disconnected reader immediately. The older 30-second watcher cleanup assumption no longer applies.
- 2026-12-26T18:48Z OS confirmed both ranges and will document the difference on GetTimes and Watch. Settings can display a value supplied by the image without offering it as a new choice.
