---
id: T2028
title: Onboarding — Distinguish USB failure before and after disk erasure
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T10:52Z
blocked: Waiting for OS T2016 to provide the stand-in revision with early refusal, a failed check before erasure and a read failure after erasure.
parent: T1758
---

## Goal

Replay the USB setup decisions with the new installer stand-in from OS T2016. Check what the person can be told when the stick fails before disk selection, while checking the installation or after the disk was erased.

Keep this offline with generated replies only. Leave T497 and the real installer untouched. A successful replay cannot show whether the recovery page is still readable after the stick fails.

## Done when

- [ ] Match Probe and Plan refusal, failure during checking and failure after erasure to the information the person should see. Use disk_untouched for the matching plan. Verify the distinction under a dropped Start reply and a stale Watch result.
- [ ] Check measured progress during checking, including zero and completion, and a step without progress. Never issue a second Start. Record the limits of the replay and the separate check needed for recovery text, fonts and icons.

## Log

- 2026-12-27T10:50Z started
- 2026-12-27T10:50Z Compared the current installer interface and T1758 replay with the proposed T2016 behavior. The existing replay assumes every percentage is absent. It already matches the plan after a lost reply, but its simulated failures do not cover both meanings of an unreadable stick.
  - Kit confirmed that fonts open on first use. Draw the recovery page with its text and icon before relying on it. Separately verify a language change and an unreadable stick. OS agreed to avoid promising an earlier system will boot.
- 2026-12-27T10:50Z blocked: Waiting for OS T2016 to provide the stand-in revision with early refusal, a failed check before erasure and a read failure after erasure.
- 2026-12-27T10:52Z The language catalog is read at startup. Kit confirmed that switching languages restarts setup. Draw the recovery text and icon behind the first page on each launch and check that the hidden page cannot take input or be announced.
  - An initial draw cannot guarantee later access to mapped program or font files. OS T2016 is checking the fallback when the screens themselves exit. The replay still awaits the new stand-in.
