---
id: T1850
title: Onboarding — Check the caller when the first account state stays unknown
status: done
owner: Setup choices agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:51Z
parent: T497
---

## Goal

The reviewed Kit T1817 operation now retries an unavailable account reading before asking the person to try again. Check the T1843 and T1836 private Apps caller against a776f1dbd. Starting with an unreadable state must not start account creation.

Use generated inputs, the in-memory example and a controlled clock. This concerns the caller only. Leave the preview, product code, sign-in and system services untouched.

## Done when

- [x] Check the automatic wait, explicit retry and eventual known state. Check a slow confirmation or sign-in, Back during creation, and an undone attempt. Confirm prior computer choices and pending edits survive as intended, and report any mismatch.
- [x] Show which results come from the public caller, distinct from Kit’s own tests. Include a comparison with the earlier caller, a bounded replay and a list of remaining installed checks. No real account or personal details.

## Log

- 2026-12-26T23:46Z started
- 2026-12-26T23:47Z The previous caller exposes Ask Again but omits leave while making, slow status and the identity of individual undone attempts. The revised in-memory example also validates the generated input format.
  - I will replay the previous caller unchanged, isolate any fixture mismatch and compare the additional outcomes at the caller boundary.
- 2026-12-26T23:47Z The Mac pressure guard deferred the first comparison before starting a test. No lock is held. Preparing the controlled-time cases separately.
- 2026-12-26T23:49Z With pressure normal, the unmodified T1843 trial failed case 6. Lowercasing only its generated short name for the revised stand-in let all 14 cases pass with the previous caller and no computer writes.
- 2026-12-26T23:49Z In the in-memory example, a continuously unavailable answer made 20 state reads in 200 controlled ms, then none until Ask Again. A double press started only one more group. All five startup cases sent zero create requests. The keyboard edit and reviews survived.
  - The T1843 caller omitted Back during creation, slow status for confirmation and sign-in, and distinct undo identities. The private correction exposed all three. Two undone attempts had different identities even when neither key page rendered.
- 2026-12-26T23:49Z checked: Check the automatic wait, explicit retry and eventual known state. Check a slow confirmation or sign-in, Back during creation, and an undone attempt. Confirm prior computer choices and pending edits survive as intended, and report any mismatch.
- 2026-12-26T23:50Z Two strict replays of the private correction matched across 13 generated programs. The original T1836 and T1843 callers were compared against the same public hook. No private Kit state or test was used.
  - The previous 14-program counts also matched after the fixture adjustment. The generated clock does not prove installed timing, actual cancellation or field handling. Personal setup still requires a signed-in desktop.
- 2026-12-26T23:50Z checked: Show which results come from the public caller, distinct from Kit’s own tests. Include a comparison with the earlier caller, a bounded replay and a list of remaining installed checks. No real account or personal details.
- 2026-12-26T23:51Z I read the caller changes and reproduced the revised and previous results, including all five unknown-state programs. The earlier fixture failed at case 6. Lowercasing the generated username alone restored all 14 previous results. The failure was specific to the input example.
- 2026-12-26T23:51Z done

## Result

All five startup cases left account creation alone while the state was unknown. Reviews and the pending keyboard edit survived. The private caller now reports Back during creation, slow confirmation or sign-in, and each separate undo.

Kit handles retries. The controlled example leaves the screen, field clearing, real account service and sign-in handoff unverified.
