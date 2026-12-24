---
id: T1196
title: Files — Let large copy and move requests stop safely before they start
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T856
---

## Goal

T1192 brought a queued stop under 50 ms during final admission, but validating a large selection could still take 316 ms. Let Files respond to cancellation and session shutdown throughout preparation. Keep the ordinary small-copy path simple.

Build on the reviewed T1173 and T1187 changes, including the evidence of the chosen destination. Keep the window and the shared shutdown deadline unchanged.

## Done when

- [x] Preserve the selected entries, order and directory identities before yielding. A canceled, replaced or superseded group never appears or starts a write. Keep already active jobs and successful writes intact, including during an attempted second submission.
- [x] Compare ordinary groups and 100,000 files with the previous code, including initial validation, a queue already in use and a view reading progress. Test rates, conflicts, cancellation and closing with generated files. Report remaining long intervals and the cost to ordinary copies.
- [x] Review the production change, scoped types and tests. Land through Kit on both Linux results. Keep actual sign-out and window interaction in T859 and T856.

## Log

- 2026-12-24T03:08Z started
- 2026-12-24T03:10Z Started on 5064ce351. The original path creates the full index and validates every selected name before yielding. The change will reuse a warm index, build a cold lookup in steps, keep private jobs until the last stamps are checked, and preserve the chooser’s directory identity across every read.
- 2026-12-24T03:15Z First Linux arm64 pilot with generated data. Closing during final admission at 100,000 entries took 14 ms with a cold listing versus 169 ms before. The same change took 164 ms with two active jobs and a subscriber rebuilding progress rows, so this case needs repeat measurements. Adding guards for interruptions across batches.
- 2026-12-24T03:17Z Added a cold and warm 4,201-file case with cancellation, copied rows, a changed parent in a later reply and caller mutation. A queue case interleaves an older job, repeated admission, mutated producer proofs, shutdown and late replies. Both failed on the old code and passed in the first draft. The Linux suite passed 423 with one platform skip, including the chooser, conflicts and rates. Repeating measurements using the actual subscribed transfer reader.
- 2026-12-24T03:19Z Second Linux replay on the revised sources passed 423 with one platform skip, scoped Files types and structure. Queued shutdown during initial validation went from 38.0 ms cold and 23.6 ms warm to 2.2 and 2.4 ms at 100,000 items. No proof read started in either new case. Generated swaps of an early and late source, the chosen parent, and a post-read replacement all refused the entire group. Late successful copies remained byte-identical, with no starts after shutdown.
- 2026-12-24T03:19Z checked: Preserve the selected entries, order and directory identities before yielding. A canceled, replaced or superseded group never appears or starts a write. Keep already active jobs and successful writes intact, including during an attempted second submission.
- 2026-12-24T03:21Z Coordinator reviewed and repeated 17 safety cases, 22 timing cases, the scoped types and the component structure checks. Linux arm64 passed 423 with one skip. The tested patch and signed local commit 2182591b6 agree. Sent to Kit for the next joint run.
  - At 100,000 files a cold or warm stop during validation took 1.6 or 3.0 ms versus 53 or 26 ms. At final admission with two active copies and the full reader, my run took 133 ms versus 834 ms. Another trial with the reader took 229 ms. This does not establish installed sign-out timing.
  - At 32 files, setup with a progress reader and overlapping stop took 6.6 ms compared with 6.1 ms before.
- 2026-12-24T03:21Z The two paired arm64 trials gave a queued stop of 22–44 ms at final admission across 100,000-file cold, warm, busy and refusal cases without readers, versus 272–326 ms originally.
  - A real progress reader took 97–229 ms through acknowledgment, or 142–197 ms with two earlier jobs. The 229 ms case spent 111 ms reading all rows at admission and 71 ms reading again while closing. A 200 ms deadline remains unproven for subscribed views.
  - The additional native write check measured 7.2 ms to prepare 32 items versus 6.0 ms before. At 100,000 another cold overlap reached 64 ms. Limits count entries per step and leave atomic append, reading and shutdown costs proportional to the group.
  - The five-file patch against 5064ce351 is ready for Apps review, with the actual session and generated Linux replays. The live window, sign-out and joint checks remain separate.
- 2026-12-24T03:21Z checked: Compare ordinary groups and 100,000 files with the previous code, including initial validation, a queue already in use and a view reading progress. Test rates, conflicts, cancellation and closing with generated files. Report remaining long intervals and the cost to ordinary copies.
- 2026-12-24T03:21Z blocked: Waiting for Apps review and joint Kit verification of the uncommitted transfer patch.
- 2026-12-24T03:21Z blocked: Apps review completed as the last local measurements arrived. The five tested files match the signed 2182591b6 patch. Waiting for joint Kit verification and landing.
- 2026-12-24T03:21Z unblocked: Review completed. The matching production change is signed at 2182591b6. The previous entry referred to the draft before signing.
- 2026-12-24T03:21Z blocked: Kit has the signed change for its next combined run. Both Linux results and landing remain outstanding.
- 2026-12-24T03:29Z Kit included 2182591b6 in the seventh joint build at cfc2f06d1. Kit reports 426 Files cases passed, 89 skipped and types clean on the Mac. Linux results and landing still pending.
- 2026-12-24T03:37Z Compared all 12 reviewed Apps patches with their versions in the joint tree at f2de64562. Each matched. Applying the originals to main produced the same Apps tree, including the Files shutdown change at f0320f925.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as 9833fe20e on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Review the production change, scoped types and tests. Land through Kit on both Linux results. Keep actual sign-out and window interaction in T859 and T856.
- 2026-12-24T05:06Z done

## Result

A large copy or move can stop during preparation without admitting part of the group. In one 100,000-item trial, a stop during validation took 1.6 to 3 ms. Publishing and reading the full queue can still take longer. Actual sign-out and window behavior remain with T859 and T856.
