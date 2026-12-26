---
id: T1652
title: Store — Follow an app that closes while its page stays open
status: done
owner: Store inventory agent
area: apps
created: 2026-12-26
updated: 2026-12-26T18:30Z
parent: T851
---

## Goal

T1445 showed that an open Store page could still offer to restart an app after its last old window closed. Use the service signal from OS T1448 and Kit T1527 to reread the local list. Keep the current job, selected source and page intact.

## Done when

- [x] Exercise a view that stays open through an exit, another launch, removal and a second update. Check a late list, a missing mark, a failed read, a reconnect and a service without the new fields.
- [x] Compare marks by value on each Watch and List reply. No network lookups or polling for this refresh. Prevent repeat reads on a missing observation, suppress unconfirmed restart advice and keep old information labelled as stale on failure.
- [x] Review the controller in the shared Store session. Verify both Linux architectures with the published service reader before landing.

## Log

- 2026-12-26T13:00Z Reviewed the OS proposal at eab54dcc8. The mark covers all open builds in this account, including a removed app. A change should reach watchers within two seconds. A known Watch can recover a missing List mark. A repeated missing reading must not start a loop.
  - On main the Store currently checks on return and after a job, with no notice of later exits. T1448 and T1527 are still on the integration branch.
- 2026-12-26T13:04Z started
- 2026-12-26T13:06Z Paired the exact Store tree of 63f088773 with Kit’s public reader at eab54dcc8 in a private branch. The existing shared Watch publishes changes to openMark even without a job change. List and Watch compare values, with no ordering between the two.
- 2026-12-26T13:09Z Five initial mounted controls failed before the change. They cover an exit with the job unchanged, a brief launch sampled only by List, repeated missing information, recovery after failure and a second update. Checking both replies in the existing detail action owner.
- 2026-12-26T13:10Z The first five controlled cases now pass, including a launch seen by List between identical Watch snapshots. The isolated Store overlay needed Kit’s existing Watch fixture restored from 25e89307f. Keeping that dependency separate from the controller change.
- 2026-12-26T13:12Z An extra failure control found a duplicate initial read after a refused List. The controller now waits for a new observation. The full Store suite passed 151 checks with strict types and structure. Adding a two-window control for unconfirmed restart advice.
- 2026-12-26T13:14Z Current restart advice needs a fresh List with an explicit answer and matching known marks. A historical completion and the last inventory keep their original values. The shared Watch serves both mounted readers. Each retained page rechecks its own local inventory.
  - List cannot verify remote offer eligibility or permissions. Retire the offer on a local check and retain the chosen source, page selection and acknowledged job. Do not make a network Look.
- 2026-12-26T13:14Z checked: Exercise a view that stays open through an exit, another launch, removal and a second update. Check a late list, a missing mark, a failed read, a reconnect and a service without the new fields.
- 2026-12-26T13:14Z checked: Compare marks by value on each Watch and List reply. No network lookups or polling for this refresh. Prevent repeat reads on a missing observation, suppress unconfirmed restart advice and keep old information labelled as stale on failure.
- 2026-12-26T13:14Z Signed local e472a4d29 for the three Store files only. All 152 mounted and controller tests passed, including eight new cases. Strict source types and controller structure passed. Both Linux architectures still need the published Kit reader and joint verification.
- 2026-12-26T13:25Z Compared e472a4d29 with the prior Store controller and checked its signature. Independently replayed 152 Store cases with no failures or skips. Both structure checks and strict types passed. Only a current explicit reading with matching marks can give restart advice.
  - Selection and job survive the read. A local List cannot validate the remote offer, so the offer waits for a reload or a new visit.
- 2026-12-26T13:25Z blocked: Waiting for OS T1448 and Kit T1527 on main before the combined Linux checks. The isolated controller replay used their proposed interface.
- 2026-12-26T17:26Z The new service fixtures add a default value for open_mark. I reproduced seven failures with those defaults both before and after adding T1727. Previously a test could omit the mark or start with a different one without causing a second local read. Keep the current service defaults and supply each intended starting observation explicitly when integrating T1728.
- 2026-12-26T17:30Z Replayed the six fixture changes independently against both newer service test files. All 152 prior Store cases passed and all 155 passed with T1727 added. The seven failures came from mixed initial observations in the test data. No controller code or expectation changed for this fix.
- 2026-12-26T17:39Z unblocked: OS merged the service and Kit’s published reader in 1b2ba2d48. Check the Store controller with the new Watch and List defaults on both architectures. The catalog reader in T1727 and T1728 can follow separately.
- 2026-12-26T17:41Z With the published service reader, strict types, both controller checks and 152 Store tests passed on the Mac. The six adjustments supply the initial readings in the tests. The controller matches e472a4d29.
  - Signed 6a2afeb7e on kit/t1652-live. Run 51984041238 started at 17:40 UTC. Check both architectures by 18:15 UTC.
- 2026-12-26T17:41Z blocked: Run 51984041238 checks the controller and its fixtures against the published Kit reader. Read the two unit logs and check the full run before landing.
- 2026-12-26T17:58Z Read arm64 unit job 160728632450. All 152 Store tests passed, including the eight cases for T1652. The staged merge with 44a2a45c2 preserves the tested Store tree exactly.
  - The three local TEST images predate the service change. T1745 prepares the installed comparison. The x86_64 jobs start after the arm64 run passes.
- 2026-12-26T18:03Z All six arm64 window jobs are green. The x86_64 build started after them, about 23 minutes after the push. This run checks the two systems in sequence. Check the remaining jobs at 18:15 UTC.
- 2026-12-26T18:06Z Replayed the merge with desktop 30 as a temporary tree. Its only changes are the same three Store files. All 152 Store checks, both controller structure checks and strict types passed with the new Kit packages. Waiting separately for x86_64 on the branch.
- 2026-12-26T18:15Z The first wait ended at 18:15 UTC. The x86_64 build took 5m57s after arm64 and all nine test jobs are running. The longest arm64 suite took 18m28s.
  - Asked Kit once about runner delays. Allow the second set until 18:39 UTC. No repeat run.
- 2026-12-26T18:15Z Kit confirmed normal timing. The x86_64 jobs started at 18:09 UTC. Expect the last between 18:26 and 18:30 UTC. Running both architectures together would remove the 23 minute delay but use more workers on a failing branch.
- 2026-12-26T18:23Z Read x86_64 unit job 160738022417 at 6a2afeb7e. All 152 Store cases passed, including the eight T1652 cases. The full window and conformance run still has to finish.
- 2026-12-26T18:30Z unblocked: Run 51984041238 succeeded on both targets. All 152 Store cases passed on each with no skipped or cancelled cases. Each architecture finished all six window jobs, pictures and conformance. The staged merge still matches the tested Store tree.
- 2026-12-26T18:30Z checked: Review the controller in the shared Store session. Verify both Linux architectures with the published service reader before landing.
- 2026-12-26T18:30Z Signed merge 4995895dc is on main. Its Store tree matches 6a2afeb7e and the three reviewed files are its only changes. The branch ran the Linux suites in sequence in about 49 minutes. Installation and live observation remain in T1745.
- 2026-12-26T18:30Z done

## Result

The detail controller refreshes its local reading when an older build closes. It only offers restart advice when the service agrees about which builds are still open. The completed update retains its original result.

Landed in 4995895dc. All 152 Store cases passed on each Linux target. T1745 covers the installed service.
