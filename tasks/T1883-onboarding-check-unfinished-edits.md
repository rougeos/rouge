---
id: T1883
title: Onboarding — Check unfinished edits against the shared computer settings helper
status: done
owner: Setup answers agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:09Z
parent: T497
---

## Goal

Kit T1780 and T1820 landed after T1821 used a scripted helper. Exercise the earlier setup caller through the public computer hooks with the shared test helper, including a keyboard that is active but has not been saved.

Before creating an account, compare all three confirmed choices with the saved values after a late change. Keep the real computer, user settings and design unchanged.

## Done when

- [x] Check an unsaved layout variant, a missing reply followed by a new press and a late earlier write. Compare the saved language, keyboard and time zone and count writes. Restarting or rereading must send none.
- [x] Keep a bounded replay with the public helper and earlier caller. Report what the helper cannot show and any difference from the earlier trial. Do not create an account.

## Log

- 2026-12-27T00:58Z started
- 2026-12-27T00:59Z The earlier caller already separates the active and saved layouts. The shared Kit helper records explicit requests and can publish a late change. I will keep the T1821 caller unchanged.
- 2026-12-27T01:00Z The two-process comparison is ready. The memory pressure guard reported 2 and stopped before running Kit. Waiting briefly for normal pressure.
- 2026-12-27T01:01Z At normal pressure the unchanged T1821 caller passed ten comparisons with the shared Kit helper on a1593a890. Three deliberate keyboard presses sent exactly three requests. An active but unsaved variant kept its draft. After an unknown result the new press worked. A late variant change on another page invalidated only the keyboard match.
  - The fresh process recovered the draft and caught separate language and time zone changes. Restart, rereads and explicit acceptance sent zero writes. The shared fake returns unknown and injects the late reading. T1821 separately exercised a broken connection. No typing map, service, real progress storage or account was exercised.
- 2026-12-27T01:01Z checked: Check an unsaved layout variant, a missing reply followed by a new press and a late earlier write. Compare the saved language, keyboard and time zone and count writes. Restarting or rereading must send none.
- 2026-12-27T01:01Z Replay with bash build/t1883/replay. The private README and trial.log document generated inputs, all ten comparisons, exact request lists and limits. No differences from T1821 on overlapping cases.
- 2026-12-27T01:01Z checked: Keep a bounded replay with the public helper and earlier caller. Report what the helper cannot show and any difference from the earlier trial. Do not create an account.
- 2026-12-27T01:09Z I compared the caller with T1821 and repeated the replay with the shared helper. The ten comparisons and request records matched exactly. I saw three deliberate writes, none on restart. This did not run the service or change account settings.
- 2026-12-27T01:09Z done

## Result

An active but unsaved layout stayed unfinished. The late reading invalidated only the keyboard comparison. Confirming saved values in a fresh process issued no writes. These checks used a simulated service and injected progress.
