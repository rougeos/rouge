---
id: T2267
title: Settings — Read and change the automatic screen lock delay
status: done
owner: apps-lock-setting
area: apps
created: 2026-12-28
updated: 2026-12-28T01:20Z
parent: T498
---

## Goal

T2205 delivered the automatic screen lock preference. Prepare the Settings controller independently of the design in T372. Keep it separate from sleep on battery and on mains power.

Use a disposable provider. Do not change a real lock timeout or choose the final list of durations.

## Done when

- [x] Check the default, an explicit duration, never and restoring the default through the shared source. Include a value not in a possible menu and an unavailable provider.
- [x] Check a refused write and a change from another reader. Leave a small private controller draft or report the concrete missing interface.

## Log

- 2026-12-28T01:15Z started
- 2026-12-28T01:16Z The screen preference stores seconds from 30 to 86400, never, or no choice. Only a successful reading with no choice means ten minutes. The shared source already encodes a reset as null. Settings can follow its automatic brightness controller and use the subscription for confirmation.
- 2026-12-28T01:17Z The private draft follows the existing Settings pattern for current readings and old callbacks. It rejects non-finite numbers, which would otherwise be sent as a reset, and keeps an explicit 600 seconds distinct from the default.
  - The public source is exported. Its named read and write types are absent from the package entry, so the draft derives its type from that source.
- 2026-12-28T01:18Z Prepared the two-reader trial with independent readings and answers over a disposable screen protocol peer. Memory pressure is elevated, so the guarded replay is waiting for normal pressure.
- 2026-12-28T01:19Z The guarded replay passed against 1df86d3c0. Two readers shared one disposable provider with 13 requests. Default, explicit 600, both limits, 317 seconds, never and reset read back correctly. Missing helper gave noService. Unknown and unavailable readings offered no edit or effective delay.
- 2026-12-28T01:19Z checked: Check the default, an explicit duration, never and restoring the default through the shared source. Include a value not in a possible menu and an unavailable provider.
- 2026-12-28T01:19Z A refused write preserved the shared value. Acknowledgement alone left it unchanged. A peer reading of 407 seconds survived a late reply for 500. A stale callback during publication and a late refusal after reopening had no effect.
  - Private controller, generated trial and replay are ready. No actual settings, display or sleep behavior was exercised.
- 2026-12-28T01:19Z checked: Check a refused write and a change from another reader. Leave a small private controller draft or report the concrete missing interface.
- 2026-12-28T01:19Z Repeated with an unused handler from a closed reader while another reader retained the identical shared snapshot. The old handler sent nothing. The final run again recorded precisely 13 requests.
- 2026-12-28T01:20Z I reviewed the controller against the public screen source and independently repeated the two-reader trial. The 13 requests included an explicit 600 seconds and a separate reset. A late reply for 500 seconds did not replace another reader’s 407 seconds.
  - This used the Kit JavaScript hooks and a disposable provider. The controller can derive the reading from the public source. No menu or real setting changed.
- 2026-12-28T01:20Z done

## Result

Two readers agreed on the default, explicit delay, Never and reset. A refused or late reply could not replace another reader’s change. No setting was sent for an invalid duration.
The private draft used a simulated provider. T498 retains the installed app check.
