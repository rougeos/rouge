---
id: T1103
title: Files — Connect work in the session queue to Kit before starting transfers
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-24T03:02Z
parent: T856
---

## Goal

Kit T1055 and the T1056 queue are on main. In T1053 a controlled host accepted Quit but the production session could still start a copy or move until the closing event arrived. Connect the actual session queue to the public work and quit calls. Keep it alive across browser closures and separate from chooser lifetime.

This prepares the existing nonvisual session for T856. Keep transfer commands, the Quit question and actual windows under T797 and T856. Never enable an interaction that can leave a person waiting on an invisible question.

## Done when

- [x] Exercise real Files startup with the host boundary controlled. Reproduce the previous problem, then show that host refusal before closing leaves source and destination intact, including a move. Confirm a later accepted job and summary clearing in a live session.
- [x] Check closing the last browser, a repeated Quit request, Cancel, Finish and Stop through the session queue. Preserve committed outcomes and never expose paths in the summary. Review the integration and verify affected checks, types and structure.
- [x] Verify the signed change with Kit on both Linux targets and land it. Record the limits of the controlled host test separately from the native presentation in T856.

## Log

- 2026-12-23T23:16Z started
- 2026-12-23T23:16Z Tracing the production lifecycle and the one shared queue on 79a8e1b5. Comparing an identity read held across Quit on copy and move, and checking whether every possible caller has an answer path.
- 2026-12-23T23:21Z With the original startup on Linux arm64, held a real identity reply until the controlled Kit host accepted Quit. Both copy and move then dispatched and committed before closing. No work announcement reached Kit.
  - The browser currently has a read-only folder source. No live command submits transfers. Binding the session can remain idle until T797 and T856 supply an answerable Quit question.
- 2026-12-23T23:22Z Only the session passes Kit’s public work and quit calls to its existing cache queue. The original code failed all four new startup cases.
  - All 22 controlled-host runs passed with generated files, native identity reads, copies and moves. Refusal left both source entries intact and the destination empty. Cancel allowed a second job, then Kit received a clear.
  - Ten focused checks and 316 affected checks passed with one platform skip. Checking composition with the chooser changes next.
- 2026-12-23T23:22Z checked: Exercise real Files startup with the host boundary controlled. Reproduce the previous problem, then show that host refusal before closing leaves source and destination intact, including a move. Confirm a later accepted job and summary clearing in a live session.
- 2026-12-23T23:25Z Final patch a050ec0815734e0a8151d7764b9191cdb28e9b95bb4e32fa9662291a74108cea on 79a8e1b5 is ready for review with a local replay in build/t1103.
  - All 370 applicable checks passed on the branch, 401 with T1098 and T1088. Both runs passed Files scoped types and structure and skipped the macOS-only missing helper case.
  - Repeated Quit kept one question. Cancel admitted another job. Finish and Stop waited for results. Late Stop preserved committed outcomes. The generated native trials controlled the host transport and window timing. No transfer command or Quit presenter is live.
- 2026-12-23T23:25Z checked: Check closing the last browser, a repeated Quit request, Cancel, Finish and Stop through the session queue. Preserve committed outcomes and never expose paths in the summary. Review the integration and verify affected checks, types and structure.
- 2026-12-23T23:25Z blocked: Waiting for Apps review before signing. Joint Kit checks and landing remain open.
- 2026-12-23T23:29Z unblocked: Apps reviewed and independently replayed the exact five files. Signing the verified local branch change.
- 2026-12-23T23:29Z Signed 5272eb1832f208b9786702b223a58847ee0b2324 locally on kit/t1103-files-work with parent 79a8e1b50f9e0886b33ff15a286dd7ae7cfd9e7a and [skip ci].
  - Verified the SSH signature against the configured public key, all five tested file hashes, the exact reviewed diff a050ec0815734e0a8151d7764b9191cdb28e9b95bb4e32fa9662291a74108cea and a clean worktree. No push or workflow.
- 2026-12-23T23:29Z blocked: Waiting for joint Kit verification on both Linux architectures and coordinator landing.
- 2026-12-23T23:30Z Apps independently reproduced the two operations finishing after Quit, four failing tests and all 22 corrected scenarios on Linux arm64. With T1088 and T1098, 401 tests passed, one Mac test skipped and Files types and structure passed. Verified the exact signed patch at 5272eb183. Sent to Kit for joint checks.
- 2026-12-23T23:32Z Kit confirmed inclusion after T1098 in the sixth joint tree. Awaiting both Linux targets.
- 2026-12-24T00:22Z Read joint run 51466643377 on ad8b82a56 at 00:21 UTC, 35 minutes after push. The arm64 build, unit and picture checks, conformance, behaviour parts 1, 3 and 4, Mac and both compositor jobs passed. Behaviour part 2 is still running. The x86_64 suite follows it. The box image and second Mac job were skipped.
  - Asked Kit once about the delay. This also holds T1054, T1078, T1081, T1083, T1087, T1088, T1090, T1092 and T1098. Independent work continues.
- 2026-12-24T00:24Z Kit traced the 26-minute behaviour job to its expanded workload. Kit reported one failure in T1070 when a check tried to press a button after the dialog had closed. The author is investigating. The retry on the same commit was queued at 00:23 UTC.
  - Keep the ten Files changes open until both targets and the landing are confirmed. Check back by 00:58 UTC. Kit has already answered the delay question.
- 2026-12-24T00:30Z Kit started a fresh run, 51473038232, on 7da40353c at 00:26 UTC. Only the T1070 window check changed since ad8b82a56. The compositor passed on both targets. The arm64 build and macOS job were still running. The second Linux target follows the arm64 tests. The 00:58 UTC status check stays in place.
- 2026-12-24T00:42Z At 00:42 UTC the new Kit run on 7da40353c had passed the arm64 build, conformance, debug and Mac job, and both compositor jobs. The four arm64 behaviour jobs, unit pictures and second Mac job were running. Linux x86_64 starts after the arm64 checks.
- 2026-12-24T00:57Z The 00:57 UTC read of 51473038232 on 7da40353c showed both Mac jobs and the arm64 unit and picture checks passed. Only the second arm64 behaviour job remained in progress before x86_64 could start. No new run requested.
- 2026-12-24T01:02Z Run 51473038232 failed after 30m05s in the second arm64 behaviour job. The components stage timed out with exit 124. The x86_64 Kit checks did not start. Both compositor jobs passed. Reported the delay to Kit. No evidence of a Files failure in the summary.
- 2026-12-24T01:02Z blocked: Awaiting a complete shared Kit run on both targets after the arm64 component checks timed out. The ten Files tasks remain open.
- 2026-12-24T01:14Z Kit traced the timeout in 51473038232 to a panel that stayed open. The next check waited for it until the job timed out. Kit fixed the panel and started full run 51480052907. A job split would not address this failure.
- 2026-12-24T01:15Z Confirmed that 76c5a69d4 includes 7da40353c with no further Files changes. At 01:15 UTC, run 51480052907 had passed both compositor jobs and the arm64 debug check. The arm64 build and Mac checks were running. Linux x86_64 is scheduled after arm64. Review by 01:55 UTC.
- 2026-12-24T01:30Z At 01:30 UTC the first arm64 behaviour group failed in run 51480052907. The decoded-pixels.small.gone check still saw one picture, 3,200 bytes, with 8.2 MiB left. The second group and other checks were running. The Linux x86_64 checks cannot start after this failure. Sent the result to Kit.
- 2026-12-24T01:33Z At 01:32 UTC the fourth arm64 group passed. The first failed. At the tested revision the allowance for private memory left after the 2,000 small pictures is 8 MiB. The measurement was 8.2 MiB. One picture can be the starting count, so this result alone does not establish a leaked picture.
- 2026-12-24T01:38Z Kit measured 2.2 and 8.2 MiB on this tree, compared with 0.2 to 0.8 MiB on earlier runs. Kit is comparing 25 samples on each revision with allocator counts before landing. The source of the extra memory remains open.
- 2026-12-24T01:44Z At 01:44 UTC all arm64 groups in run 51480052907 had results. Only the first group failed in the component memory check. Unit pictures, conformance, macOS, both compositors and groups two to four passed. The x86_64 Kit suite was skipped. Keep the ten tasks open pending the Kit follow-up.
- 2026-12-24T01:54Z Kit compared 30 samples on each revision. Both used 0.33 to 0.44 MiB. The process reading could jump by a whole 2 MiB page retained by a memory pool.
  - The corrected check measures memory in use against 1 MiB. The shared build is running again at 584242e90 in 51486420154.
- 2026-12-24T01:54Z blocked: Awaiting the two Linux results on 584242e90 in 51486420154 with the revised memory check.
- 2026-12-24T02:25Z The revised memory check and all four arm64 groups passed in 51486420154. The longest group took 26 minutes 48 seconds. The x86_64 build had started by 02:25 UTC.
- 2026-12-24T02:25Z blocked: Awaiting x86_64 in run 51486420154 on 584242e90. All arm64 checks have passed.
- 2026-12-24T02:26Z Kit landed bb303d555 in b6fe0bf4e while x86_64 was still building. Compared all of apps and kit with 584242e90 in 51486420154. Both directories match. The arm64 and macOS checks passed.
- 2026-12-24T02:26Z blocked: On main. Waiting for the x86_64 result of 51486420154 before closing this task.
- 2026-12-24T02:57Z At 02:57 UTC the x86_64 build, conformance and groups one, three and four had passed. Group two and unit pictures were still running. Asked Kit once for the final counts at the deadline.
- 2026-12-24T03:02Z Run 51486420154 on 584242e90 passed on both Linux targets. Kit reported 492 Files tests passed and one skipped per target, with no failures.
  - The apps and kit directories match the merge at b6fe0bf4e. Kit agreed to wait for both results before the next merge.
- 2026-12-24T03:02Z checked: Verify the signed change with Kit on both Linux targets and land it. Record the limits of the controlled host test separately from the native presentation in T856.
- 2026-12-24T03:02Z done

## Result

Files asks Kit to register work before starting a transfer. A refusal leaves the files intact. The host was controlled in the tests. T856 retains native presentation and T859 retains installed shutdown. Landed at bb303d555.

Both Linux suites passed. Kit landed the change before the x86_64 result.
