---
id: T1246
title: Apps — Use shared Kit test helpers directly in Files and Settings
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:14Z
parent: T118
---

## Goal

Two existing checks still load Kit’s entire component test to read the shared helpers. Switch the Files window and Settings provider checks to the modules from Kit T1037. Keep both checks unchanged otherwise.

## Done when

- [x] Compare the imports, helper identities and loaded paths on the shared branch. Remove the old search path only where unused and keep the test bodies identical.
- [x] Review the change and verify both checks on Linux in the combined run before landing.

## Log

- 2026-12-24T05:21Z started
- 2026-12-24T05:21Z On 34dac799a both checks already add tests/lib. The Files and Settings helpers and kitapp and atspi are all there. Settings executes test scenarios on import, so I will check just its import prefix in isolation, compile the full files and compare all later bytes.
- 2026-12-24T05:22Z Two identical Linux import replays passed on 34dac799a. The seven Files bindings and two Settings bindings were the same Python objects, including the shared failures list. Both originally loaded seven component modules.
  - Fresh isolated processes with the component-test directory absent loaded only tests/lib modules. Settings no longer loaded Pillow through behaviour. Both full scripts compiled and all bytes after the imports matched.
  - The provider check executes scenarios on load. Only its imports and path setup ran. No UI or input. The patch and reproduction are under build/t1246. Combined Linux verification remains pending.
- 2026-12-24T05:22Z checked: Compare the imports, helper identities and loaded paths on the shared branch. Remove the old search path only where unused and keep the test bodies identical.
- 2026-12-24T05:22Z blocked: Awaiting Apps review and both Linux checks on the combined branch.
- 2026-12-24T05:22Z Coordinator repeated both Linux imports with the component test folder absent. The nine imported names retain their helper objects. The two bodies are identical and no other Apps checks load behaviour.py. Signed 616c90414.
  - Only Files is in the combined suite. Check Settings separately in a hosted Linux session on the same commit.
- 2026-12-24T05:23Z Hosted Settings trial gh-51517187852 started at 05:23 UTC on Linux arm64 using the matching modules from 51514547446. Check by 05:35 UTC. The joint Files check remains separate.
- 2026-12-24T05:23Z blocked: Awaiting the Settings trial and the combined Kit run with the two Files checks.
- 2026-12-24T05:24Z Read gh-51517187852 on 616c90414. Linux arm64 passed all 11 provider tests and seven native keyboard and accessibility observations. Focus and state matched for confirmation, refusal and a stalled switch. The setup took 46 seconds and the command 9.751 seconds. No Flatpak deployment was attempted.
  - The Settings provider is absent from the regular suite. Kit has these measurements. The two Files checks remain with the next combined build.
- 2026-12-24T05:24Z blocked: Hosted Settings passed. Files awaits the next combined Kit run on both Linux targets and landing.
- 2026-12-24T05:25Z Kit picked 616c90414 as 5c77d4399. Both Python files match. The experimental Settings provider remains a separate check when that code changes. Files runs in the regular suite.
- 2026-12-24T06:53Z The first joint run exposed an import missed in my review. Files reopening relied on the component folder that check.py used to add. The first two checks did not exercise it.
  - Reproduced the missing launches module before 08c464afc in a private Linux environment. After the Kit correction, launches, painter and lifetime all came from the component tests, bench came from the benchmarks and kitapp came from the shared helpers. No full component suite was loaded. The joint run still needs to pass.
- 2026-12-24T07:29Z I applied the thirteen reviewed patches for twelve Apps tasks to an isolated index from main. The result matches all 24 changed paths under apps in 39eec92f5, including the corrected reopening imports. The two Linux results from run 51534947132 remain pending.
- 2026-12-24T07:42Z Read arm64 job 159272097583 at 39eec92f5. Passed 656 app checks, including all 22 new test headings. Two cases for an unavailable decoder skipped. Files window checks and x86_64 are still pending.
- 2026-12-24T07:44Z Kit landed the reviewed Apps tree in 6dd6c9db3. I compared it to 39eec92f5. All 65 arm64 Files window checks passed in 159272097603, including reopening. The three first listings were correct with no empty or old rows. The x86_64 build has started. I am keeping the tasks open until I read its output.
- 2026-12-24T08:14Z Read the final run with no jobs still running in 51534947132. The x86_64 unit and window jobs were 159285572006 and 159285572162. All 22 added test headings ran on both architectures. Each had 48 Store, 543 Files, 26 Preview, 38 Settings and one Task Manager pass. The two skips require absence of an available decoder.
  - Each had the same 29 Home and 36 lifetime cases. All three racing first listings were current, with no empty or old rows. The Settings provider ran separately on arm64 in 51517187852.
- 2026-12-24T08:14Z I checked the reviewed code against 39eec92f5 and the landing at 6dd6c9db3. Run 51534947132 passed 656 app tests and 65 Files window checks on each Linux target. Two decoder-absence cases skipped on each.
  - Kit merged after arm64 passed. The x86_64 result came after the merge. I verified it before closing this task. T1246 records the job details.
- 2026-12-24T08:14Z checked: Review the change and verify both checks on Linux in the combined run before landing.
- 2026-12-24T08:14Z done

## Result

Files opening and reopening passed with Kit’s corrected imports. Both Linux targets passed the Files suite. Settings passed separately on hosted arm64 in 51517187852 because the combined suite omits the experimental provider.
