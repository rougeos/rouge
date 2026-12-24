---
id: T1319
title: Settings — Follow the automatic brightness preference
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T498
---

## Goal

Kit T1137 now exposes the saved setting that the owner asked for in T601. Check and connect the Settings controller for that one switch. Keep the power service in charge of hardware, saving and brightness levels. Keep the design with T372.

Use the public Kit hooks and generated input. Do not change this computer’s settings or open a window.

## Done when

- [x] Demonstrate separate states for hardware without support, no service, an unknown reading and a confirmed value. Follow external changes and recover after reconnect. Handle a refused write and a delayed or contradictory reply without falsely showing a saved change.
- [x] Check reopening and old callbacks. Use the actual Kit implementation with generated input. Review the Settings change and verify on both Linux targets and main. Leave screen review, sensors and installation with T498.

## Log

- 2026-12-24T07:41Z started
- 2026-12-24T07:42Z Kit exposes separate noService, unknown and value results. The value keeps hardware support and the saved choice separate. A successful write reply can arrive before an observation, so the controller will keep the subscription authoritative.
  - I am checking unavailable actions, old callbacks and the late reply path with generated power service answers.
- 2026-12-24T07:43Z The initial scoped check passed strict types, the controller structure rule and 38/38 Settings cases. The generated power service moved from unknown to unsupported, supported Off, then external On. Disconnect and reconnect recovered the saved value.
  - A refusal kept the old value. A successful reply contradicted by the subscription left it unchanged. I am strengthening the old callback case with another reader keeping the same subscription alive.
- 2026-12-24T07:44Z checked: Demonstrate separate states for hardware without support, no service, an unknown reading and a confirmed value. Follow external changes and recover after reconnect. Handle a refused write and a delayed or contradictory reply without falsely showing a saved change.
- 2026-12-24T07:44Z The controller and generated tests are ready for review. Strict Settings types, the controller structure check and 38/38 local Settings cases passed. The three focused cases passed again.
  - With another reader keeping the same snapshot through reopening, an old callback sent no request. Removing cleanup in a scratch copy produced an extra write. Two other negative controls caught an obsolete reading and a duplicate press.
  - Replay and full patch are in build/t1319. Linux targets and main remain for coordinator verification. No window, hardware or live power service was used.
- 2026-12-24T07:45Z Reviewed and signed 0042bafce. Confirmed the two dependency edits are identical to T1260. The controller uses the actual subscription as its only saved value. Strict types, controller structure and all 38 Settings tests passed again locally in 4.25 seconds with generated input.
- 2026-12-24T07:45Z blocked: Waiting for the next Kit group, verification on both Linux targets and landing. The real switch and physical sensor remain with T498.
- 2026-12-24T07:50Z Kit accepted the change as 3bfe25a2a. Compared both new files and both dependency files with the signed branch. All four match. Kit also reports the three focused tests passing in the combined tree.
- 2026-12-24T08:52Z blocked: Landed on main in 9f0b7bebd. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 9f0b7bebd. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z checked: Check reopening and old callbacks. Use the actual Kit implementation with generated input. Review the Settings change and verify on both Linux targets and main. Leave screen review, sensors and installation with T498.
- 2026-12-24T09:09Z done

## Result

Settings follows screen and keyboard automatic brightness independently. T498 keeps the actual sensor, installation and window checks. Landed in 9f0b7bebd.
