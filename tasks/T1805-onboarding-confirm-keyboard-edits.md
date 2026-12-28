---
id: T1805
title: Onboarding — Confirm keyboard edits through Kit’s saved answers
status: done
owner: Setup answers agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:02Z
parent: T497
---

## Goal

T1778 found that the active keyboard could change while the old layout was still saved. Kit T1780 now has a reader and a test service. Use the public interface in an isolated setup controller and compare its answers with the earlier trial.

Keep setup independent of the installer and the owner’s pending design review. No real computer settings are changed.

## Done when

- [x] Use the published Kit keyboard source and generated replies to change the layout and variant, then return to the original. Exercise an older saved value, a replaced choice, a lost reply and a restart. Count writes and check when setup can safely show a saved answer.
- [x] Verify an unknown answer cannot advance setup and an unfinished edit survives a late reply. Give a replay and report remaining limits on the actual computer. Share any reproducible mismatch with the coordinator before changing an interface.

## Log

- 2026-12-26T21:55Z started
- 2026-12-26T21:57Z Read Kit ec9ff178e and T1778. The public keyboard has separate inForce and kept values. Kit checks the reading time. The hook exposes only the latest write’s pending state and refusal.
  - The provided fake returns one configured result for every write. I will use it directly and separately script delayed, superseded and missing replies through the same public hooks.
- 2026-12-26T21:58Z The private controller typechecked and passed 22 generated process cases on ec9ff178e. The Kit stand-in recorded five changes across French, Swiss and multi-layout choices and back. Reapplying the saved but inactive pair took one request. An identical active and saved pair took none.
  - A delayed reply left a new draft untouched. Five fresh processes each sent zero writes. The scripted helper recorded a write before exiting without a reply. The hook returned unavailable with an unknown source. This does not prove that the service never saw a request. I reported that distinction to the coordinator.
- 2026-12-26T21:58Z checked: Use the published Kit keyboard source and generated replies to change the layout and variant, then return to the original. Exercise an older saved value, a replaced choice, a lost reply and a restart. Count writes and check when setup can safely show a saved answer.
- 2026-12-26T22:00Z Two full runs of 25 fresh processes agreed. The Kit stand-in saw 10 requests in 17 cases. An extra scripted helper saw 11 in eight cases. These are helper inputs, not service calls.
  - Matching the saved value after an unknown response or watcher restart left the edit for review. A late success also preserved a newer edit with identical strings. No restart wrote anything by itself.
  - Replay and limits are in build/t1805. The helper owns timing and service serialization. Setup authority, physical typing and durable draft restoration remain untested. No code on the board or in the preview changed.
- 2026-12-26T22:00Z checked: Verify an unknown answer cannot advance setup and an unfinished edit survives a late reply. Give a replay and report remaining limits on the actual computer. Share any reproducible mismatch with the coordinator before changing an interface.
- 2026-12-26T22:02Z Replayed all 25 cases with strict type checking on ec9ff178e and on Kit’s correction 4fc2e0546. Only the result of a helper exiting after reading a write changed, from unavailable to unknown. A deliberate unavailable reply stayed distinct.
  - The controller retained the edit even on a matching readback. All five simulated restarts issued zero writes. Reported both runs to Kit T1780.
- 2026-12-26T22:02Z done

## Result

The private setup controller kept an unfinished choice after a late or missing reply. It waited for matching active and saved keyboard values before advancing. Kit corrected the ambiguous result in T1780 on its branch.

The trial used generated replies and restored drafts. Physical typing, setup permissions and restoring a draft from disk still need an installed system.
