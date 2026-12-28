---
id: T2156
title: Settings and Software — Read the first start of this installation from Apps.Access
status: in-progress
owner: apps-disk-queue
area: kit
created: 2026-12-27
updated: 2026-12-27T20:31Z
blocked: Ready and read (kit/t2156-apps-access, 0edd3b7ce). It lands together with the base's branch for the first dialog, which the base's coordinator merges.
parent: T1733
---

## Goal

With OS 0c5584913, Kit’s appsService interface test fails on Access.access_missing for answers-not-readable. The same check passes on matching main. In T2155 the Access reader returned the same value for first_start true, false and absent. Settings could then show an earlier installation’s answer.

Expose the first-start reading independently from the permission report. Keep absent or unreadable state distinct from false. A report can still be present when the first start is unknown. The OS will supply declared permission names separately. Avoid deriving them from the package report or the whole Answers vocabulary.

## Done when

- [x] Check against OS examples and a service without these fields. Keep a valid report when first_start_missing is present and a valid first_start when the report is missing. Cover answers-not-readable and unknown future reasons.
- [x] Tell Apps how Settings should identify a pending first start after reinstall. Check whether Answers also needs to expose asked and files through T1744. Do not equate the branch installation with the whole app folder.

## Log

- 2026-12-27T18:08Z assigned: apps-disk-queue
- 2026-12-27T18:08Z OS requested a branch from main for Kit review and a joint merge with T1733. Include asks and asks_missing. An empty list means no requests. Neither field on an older service leaves the list unknown.
  - Settings follows Apps.Watch and List for an installation change. T1744 follows the Answers revision. OS confirmed Settings does not need asked or files from Answers for this check.
- 2026-12-27T18:08Z started
- 2026-12-27T18:09Z The Access reader currently skips the first-start field. Kit already reads a value and its missing reason as a Given and rejects conflicting fields. I’ll use that for the first start and the declared names, independently of the access report.
- 2026-12-27T18:10Z Added independent isFirstStart and asks readings to InstalledAccess. A missing pair stays unknown, an empty list stays empty and unfamiliar permission names keep their order. The tests include malformed replies over the test socket.
  - The new readings describe one installation. Settings can retire old reads on a change in List, even when the build looks identical.
- 2026-12-27T18:12Z Documented that first start concerns the permission question. A start at sign-in can skip it. Settings can use Access directly without adding asked or files to Answers. The branch installation from List cannot identify the whole app folder.
  - Local checks deferred while memory pressure was elevated. The OS snapshot also adds an About example outside this change.
- 2026-12-27T18:12Z checked: Tell Apps how Settings should identify a pending first start after reinstall. Check whether Answers also needs to expose asked and files through T1744. Do not equate the branch installation with the whole app folder.
- 2026-12-27T18:12Z Checked 3 Access examples from main and 3 from 0c5584913. The new reader retained the report, including when the pending question was unknown. All 183 Software tests, 15 Answers tests and the System and useAppAccess type checks passed.
  - Kit Apps passed 22 of 24. On this OS snapshot the interface test still lacks the declaration pair, and the recorded About answer needs its own reader. Both checks remain strict.
- 2026-12-27T18:13Z blocked: Waiting for OS T1733’s declaration fields and examples. The independent About example also needs a matching reader.
- 2026-12-27T18:14Z unblocked
- 2026-12-27T18:14Z Kit requested the publisher information from About on the same branch. T1734 will use it after design review. Keep a name from the app distinct from one supplied by the source. An unfamiliar maker is unconfirmed. Only a confirmed source can supply a publisher.
  - The service can take twenty seconds. Allow time for the reply and let the caller cancel. Keep every recorded example in the test.
- 2026-12-27T18:15Z Added Apps.About for Kit. A name travels with its origin. Only a name from the source is a catalogue name. An unfamiliar maker stays unconfirmed and only a confirmed maker has a publisher. The method allows 25 seconds for a catalogue read that can take 20.
- 2026-12-27T18:16Z The About example now passes. Tests cover the origin of the name against all three maker values, unfamiliar words and a cancelled lookup after 20 simulated seconds. A missing reason of the wrong type is an unreadable reply.
  - With 0c5584913, 24 of 26 Apps tests pass. The remaining checks both need asks in Access. The unchanged Answers suite, Software suites and scoped types still pass.
- 2026-12-27T18:17Z As a separate control, adding only the proposed declaration pair and generated lists to a disposable copy of the OS examples and interface made all 26 Apps tests pass. The unchanged snapshot remains at 24 of 26. A run against the OS revision is still needed.
- 2026-12-27T18:17Z blocked: Awaiting the OS T1733 revision with asks in the Apps interface and Access examples.
- 2026-12-27T18:18Z unblocked
- 2026-12-27T18:18Z Final check with OS 9aa0702bb passed all 26 Kit Apps tests, including the strict interface and every recorded example. Three Access examples each from the previous service, 0c5584913 and 9aa0702bb matched.
  - All 15 unchanged Answers tests and all 183 Software controller tests passed with no skips. System and useAppAccess types passed. These were local reader and test socket checks only.
- 2026-12-27T18:18Z checked: Check against OS examples and a service without these fields. Keep a valid report when first_start_missing is present and a valid first_start when the report is missing. Cover answers-not-readable and unknown future reasons.
- 2026-12-27T18:18Z Handed the five Kit files to Apps for Kit review and the joint OS merge. Keep a new installation’s earlier answers out of the switches until a fresh Access reading. No change to Answers, OS or UI.
- 2026-12-27T18:19Z I reviewed the five files and repeated the checks with 9aa0702bb. All 224 tests passed locally without skips. All nine Access examples across three OS revisions and the scoped types passed.
  - Signed cd714e56a on kit/t2156-apps-access for Kit review. OS will integrate it together with the service. Neither half passes the strict interface check alone.
- 2026-12-27T18:28Z assigned: apps-disk-queue
- 2026-12-27T18:28Z The desktop's coordinator read the branch at cd714e56a and accepts it. All 26 tests pass with the service's new interface and its recorded answers put beside it; without them two are red, as they must be. It goes to main together with the service.
- 2026-12-27T18:29Z Kit confirmed OS may integrate cd714e56a directly if ready before group 43. If group 43 lands first, Apps will refresh the branch and check both sides together before the OS merge.
- 2026-12-27T18:35Z Repeated the reader checks on OS ada3b3a59 after the Answers signal was added. All 224 tests and nine Access examples still passed. This checks reply decoding. Following the file remains in T1744.
- 2026-12-27T18:44Z Merged desktop 43 at 993d12960 into the reader branch. Signed and pushed 0edd3b7ce. Both change notes remain.
  - Against OS ada3b3a59 the scoped types, nine Access examples, 26 Apps, 15 Answers and 183 Software checks passed again. OS has the head for the joint landing.
- 2026-12-27T18:51Z The merge preview of 0edd3b7ce with OS 83422926c is clean. The Kit reader and Software match the work branch. The OS interfaces and recorded examples match the new service branch.
  - Repeated the scoped types, nine examples and 224 checks against those inputs. All passed. This does not exercise the installed service.
- 2026-12-27T20:31Z blocked: Ready and read (kit/t2156-apps-access, 0edd3b7ce). It lands together with the base's branch for the first dialog, which the base's coordinator merges.
