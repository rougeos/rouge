---
id: T1751
title: Settings — Follow sleep times on battery and when plugged in
status: in-progress
owner: Settings permissions agent
area: apps
created: 2026-12-26
updated: 2027-01-01T15:15Z
blocked: The actual caller and installed Settings check need the T090 service on an image and the T372 design review. Check a computer with no battery as well as a portable computer.
parent: T498
---

## Goal

D430 provides separate idle sleep times for battery and mains power. T090 supplies the service to read and change them. Keep the lid and the shorter unattended wake rule separate.

Start with a private controller using the Settings service description and Kit’s followService. Keep every value exactly as supplied. A change to one duration must preserve the other, including a duration that is absent from the menu. Show Never when plugged in. The battery choice is open in T090.

Review the visible controls through T372 before checking the installed window.

## Done when

- [x] Show the current values, a missing service and read-only access. Check the signed-in user’s authority to change either value. Preserve exact seconds, including unfamiliar durations.
- [x] Check an update from a second window before and during a change, a refusal and an uncertain reply. Avoid overwriting a newer value or repeating a save after a lost reply.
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
- 2026-12-26T18:48Z The first 26 cases passed, including three through Kit’s real transport on private generated sockets. One shared subscription accepted a change after silence past its 110 ms test timeout while a non-subscription control timed out.
  - Eight close and reopen cycles each released the old stream. GetTimes and Watch preserved the TEST image zeroes, 1 and 604,800. The writer rejected battery zero and kept the other value out of each request.
- 2026-12-26T18:49Z The first extended run passed 45 of 46 checks. A lost save followed by TooManyWatchers on the fresh Watch overwrote the uncertain save outcome with the separate read failure. Keeping both facts in the private controller and checking explicit reread without resubmission.
  - Both orders of simultaneous battery and plugged changes passed. A single-duration request preserved a newer, undelivered value from the other reader.
- 2026-12-26T18:51Z The private controller now keeps an uncertain save separate from a Watch failure. An explicit retry starts a read, preserving that uncertainty through the first fresh answer. The refused or lost save never repeats.
  - After correcting one trace callback, two runs passed strict types and all 50 cases. The 27 socket cases received 60 Watch, 8 GetTimes and 19 single-duration SetTimes requests and all 87 connections closed. The other 23 cases use direct generated observations.
- 2026-12-26T18:51Z checked: Check an update from a second window before and during a change, a refusal and an uncertain reply. Avoid overwriting a newer value or repeating a save after a lost reply.
- 2026-12-26T18:51Z I reproduced the corrected 50 cases including 27 over isolated sockets. A missing service made no reconnect attempt. With the save answer lost and a second read refused, the new model kept both outcomes.
  - The test service cannot verify the caller’s actual rights, hardware or visible controls. Two simultaneous edits of the same timer still resolve in acceptance order.
- 2026-12-26T18:51Z blocked: The actual caller and installed Settings check need the T090 service on an image and the T372 design review. Check a computer with no battery as well as a portable computer.
- 2026-12-26T18:52Z Replay with bash build/t1751-watch/replay. The README, checked and repeat logs, and recorded per-case requests are ready. Current effective zero on battery can come from the image. It does not mean zero is an available battery choice.
  - Generated permission answers do not establish actual authority. T372 review, the installed service, connection limits and hardware still need separate checks.
- 2026-12-26T19:02Z OS clarified the current TEST image reports 600 and 1,800 seconds. A separate switch inhibits sleep there. The earlier zero readings are generated edge cases or possible fallback values.
  - Never is limited to idle sleep. After a wake without input, the computer still returns to sleep in two minutes.
- 2026-12-26T19:26Z Compared 03de2965c with the private trial. The types match. The service clarifies that a write made while saved values are unavailable gives the unmentioned duration its image default. Reread both after saving.
  - The private reader can wait through silence. Once an established subscription disconnects, it currently needs an explicit retry. OS asks clients to reconnect on service restart.
- 2026-12-26T19:41Z T1763 verified shared recovery after the sleep service restarts. With two windows the private reader opened one replacement subscription in about a second. It reread both effective values after a save and sent only the changed duration. When the initial service was absent it waited for an explicit retry.
  - The installed check and T372 review remain open. Two unseen edits of the same duration still have no conflict check.
- 2026-12-26T22:38Z OS T090 landed in 10bfb5ad3 with the same Sleep interface as the private trial. The defaults are ten minutes on battery and thirty on mains power. The two-minute return to sleep after an unattended wake is separate.
  - Test and development images inhibit automatic sleep. The controls and real hardware still need checking after T372.
- 2026-12-29T07:25Z On installed image 23, OS saw “Only an administrator can change sleep times.” in Power for a non-administrator. The administrator controls and hardware behavior still need verification.
- 2027-01-01T15:15Z Image 40, x86_64 (runs 53151714433, 53153374143): with no battery only When Plugged In shows and matches the service; 1,234 seconds set elsewhere shows at once; a choice is saved and the battery time kept; a stopped service is said and Try Again works; a standard account reads the time and cannot change it. The on-battery time needs a computer with a battery.
- 2027-01-01T15:15Z checked: Show the current values, a missing service and read-only access. Check the signed-in user’s authority to change either value. Preserve exact seconds, including unfamiliar durations.
