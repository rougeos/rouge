---
id: T2028
title: Onboarding — Distinguish USB failure before and after disk erasure
status: done
owner: apps-t2028
area: apps
created: 2026-12-27
updated: 2026-12-27T11:19Z
parent: T1758
---

## Goal

Replay the USB setup decisions with the new installer stand-in from OS T2016. Check what the person can be told when the stick fails before disk selection, while checking the installation or after the disk was erased.

Keep this offline with generated replies only. Leave T497 and the real installer untouched. A successful replay cannot show whether the recovery page is still readable after the stick fails.

## Done when

- [x] Match Probe and Plan refusal, failure during checking and failure after erasure to the information the person should see. Use disk_untouched for the matching plan. Verify the distinction under a dropped Start reply and a stale Watch result.
- [x] Check measured progress during checking, including zero and completion, and a step without progress. Never issue a second Start. Record the limits of the replay and the separate check needed for recovery text, fonts and icons.

## Log

- 2026-12-27T10:50Z started
- 2026-12-27T10:50Z Compared the current installer interface and T1758 replay with the proposed T2016 behavior. The existing replay assumes every percentage is absent. It already matches the plan after a lost reply, but its simulated failures do not cover both meanings of an unreadable stick.
  - Kit confirmed that fonts open on first use. Draw the recovery page with its text and icon before relying on it. Separately verify a language change and an unreadable stick. OS agreed to avoid promising an earlier system will boot.
- 2026-12-27T10:50Z blocked: Waiting for OS T2016 to provide the stand-in revision with early refusal, a failed check before erasure and a read failure after erasure.
- 2026-12-27T10:52Z The language catalog is read at startup. Kit confirmed that switching languages restarts setup. Draw the recovery text and icon behind the first page on each launch and check that the hidden page cannot take input or be announced.
  - An initial draw cannot guarantee later access to mapped program or font files. OS T2016 is checking the fallback when the screens themselves exit. The replay still awaits the new stand-in.
- 2026-12-27T11:16Z Confirmed the three damaged stick cases and the slow check in the stand-in at 2f0e0f23c. The replay will use a fresh Probe at disk choice and compare the full Watch plan with the confirmed one.
- 2026-12-27T11:17Z started: OS supplied the stand-in at 2f0e0f23c. Apps is replaying it offline and checking the decisions against the service.
- 2026-12-27T11:17Z unblocked
- 2026-12-27T11:18Z Six offline runs took 8.366 s. The first Probe began reading. A later Probe still listed four disks but refused the computer with source, and Plan returned ComputerRefused. Offer no disk and ask for a replacement stick.
  - Checking failed at 70% with disk_untouched true. The late failure reached 100% during checking, then failed in copying with disk_untouched false. Keep the warning that the disk was already erased when Probe and Plan refuse again.
  - Each accepted run showed 0% and returned Busy to the fake Restart while checking. Other steps had no percentage.
- 2026-12-27T11:18Z Independently let the simulated stick fail between Plan and confirmation. Start acknowledged the plan. Watch reported source with disk_untouched true. A late subscriber could receive the failure directly.
  - A simulated launch error after the read produced start through Watch. A separate failed_early run reported checking without a percentage and then not_started. Both accepted Start once and left the disk untouched.
- 2026-12-27T11:18Z Added a one-second pause before disk choice. Both repeats began the waiting case at 40% and failed at 70%. Other checks showed 0% and reached either 70% or 100%. Output matched apart from runtime, 9.036 s and 8.995 s.
  - For both failure timings, closing the socket before reading Start still recovered the exact plan through Watch. No plan received a second Start.
  - Injected an older terminal result for the same disk with another plan token. It could neither settle a missing reply nor replace the matching result. In both late failures this excluded an earlier claim of an untouched disk.
- 2026-12-27T11:19Z Reviewed the service, Varlink interface and replay. The independent repeat took 9.285 seconds. All six results matched both earlier runs, including the lost replies and the injected Watch results.
  - Generated disks and one private socket per run. No real disk, reboot or setup window. Check the translated recovery text, fonts and icons in a running installer after a language change and a read failure.
- 2026-12-27T11:19Z checked: Match Probe and Plan refusal, failure during checking and failure after erasure to the information the person should see. Use disk_untouched for the matching plan. Verify the distinction under a dropped Start reply and a stale Watch result.
- 2026-12-27T11:19Z checked: Check measured progress during checking, including zero and completion, and a step without progress. Never issue a second Start. Record the limits of the replay and the separate check needed for recovery text, fonts and icons.
- 2026-12-27T11:19Z Replay command from the main checkout is python3 -B build/t2028/replay.py. Notes and both generated outputs are beside it. The temporary stand-ins and sockets were removed.
  - This verified the protocol and local screen decisions only. Separately draw the localized recovery text, glyphs and icon on every launch, including after a language change. Check that the hidden page takes no input and is silent to accessibility tools.
  - Verify that recovery remains readable when the stick fails and that a fallback appears if the screens exit. No real disk, installer service, network, reboot or T497 change. Ready for coordinator review.
- 2026-12-27T11:19Z done

## Result

Replayed the three damaged stick cases against OS T2016 at 2f0e0f23c. A refusal blocks disk selection. A matching Watch result distinguishes an untouched disk from an erased one, even after a lost Start reply. Each accepted plan was started once.

The check can begin at 0% or partway through. At 100% the installation can still fail. Watch can also report a launch failure after Start succeeds.

Offline simulation only. Verify the translated recovery page and the fallback under a real read failure separately. T497 is unchanged.
