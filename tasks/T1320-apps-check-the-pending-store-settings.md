---
id: T1320
title: Apps — Check the pending Store, Settings and Files changes together
status: done
owner: apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T09:14Z
parent: T118
---

## Goal

The three apps now use the same app jobs service. T1272 compared earlier versions. Assemble the reviewed changes in the proposed landing order and check for conflicts with the latest shared tree before the next hosted check.

Account for the changed spelling of grouped updates, the two independent additions of the Settings dependency and the first Watch fix. Preserve the separate installed runs and design reviews.

## Done when

- [x] Verify exact patch order, dependencies and the combined app code against the signed work. Record any integration corrections and hand the order to Kit.
- [x] Compare the shared Kit tree to the reviewed Apps changes and read the applicable checks on both Linux targets. Keep the actual service and lifetime trials separate.

## Log

- 2026-12-24T07:44Z started
- 2026-12-24T07:44Z The Apps tree in 6dd6c9db3 matches the joint build. Comparing the pending four Files changes, eight Store changes and the Settings switch against that revision. Kit T1254 still needs OS T516.
- 2026-12-24T07:45Z The pending group is seven Store changes now, eight with T1318. The first twelve app patches and the Kit package patch apply cleanly to 6dd6c9db3. All changed app files match their signed tips. T1261 at 84ce318b5 and the rebased 4701f685c supply identical files. Use only one.
- 2026-12-24T07:47Z Settings at 0042bafce and Store at 7f2f63d35 have been reviewed and sent to Kit. Both Settings additions use the same dependency patch. Replaying the combined group on the latest main application code in isolation.
- 2026-12-24T07:48Z The combined replay now includes 7f2f63d35 and 0042bafce. All 16 app and dependency paths match signed sources. Strict types, six controller checks, three manifests, 98 Store and 47 Settings checks passed on the first pass. Files and the modeled grouping change are next.
- 2026-12-24T07:50Z Repeated 196 checks for each of the current and proposed public spellings. The 18 shared traces matched exactly. The actual reader passed with the T516 interface. The old interface failed on the installation location as expected. The approved spelling still requires the Kit enumeration assertion to compare the decoded name.
- 2026-12-24T07:50Z checked: Verify exact patch order, dependencies and the combined app code against the signed work. Record any integration corrections and hand the order to Kit.
- 2026-12-24T07:50Z blocked: Waiting for OS T516 and the next Kit tree containing the service group. T1319 is already in the next tree. The rest still need matching revision and Linux checks.
- 2026-12-24T07:52Z Built the expected application tree in separate indexes from 6dd6c9db3 and the newer Kit tree at 3bfe25a2a. Both produced 3c8c6610e, including the two Settings changes in the opposite order to the first trial. The Settings package and lock match in both.
- 2026-12-24T07:59Z The shared run record now shows success for the targeted T516 repeat 51534495517. Awaiting the OS review and merge before comparing the joint service tree. The public spelling and Files startup change will need to be included in the comparison if they join this group.
- 2026-12-24T08:01Z Applied the reviewed service changes on top of the ninth group at 186cb10b2 in an isolated index. The expected Apps tree is 6925005c3, now including both T1319 and the T1322 change. The Settings package and lock still match both signed changes.
- 2026-12-24T08:03Z I repeated the combined checks with the new Files startup from 186cb10b2. Each service spelling passed 326 cases including 163 Files cases, with 21 Linux skips. All 18 shared traces matched. Strict types passed for both variants. This used the proposed service interface and generated replies only.
- 2026-12-24T08:06Z OS T516 landed as 2efe2b965. The interface is byte-identical to the one used here. Reread the error guidance. A failed lookup or job need not identify which source failed. Keep the source name out of that explanation.
- 2026-12-24T08:06Z blocked: Waiting for the pending service clients to be included in the combined Kit build on both Linux targets. OS T516 is on main.
- 2026-12-24T08:09Z The Apps tree on Kit’s 70df137b5 matches the full reconstruction from the 15 reviewed changes. I ran the combined trial again using the actual Kit packages and controlled replies.
  - Strict types passed. All 326 local checks passed with 21 Linux-only skips. The 18 traces including grouped updates matched the earlier run.
- 2026-12-24T08:17Z Included T1329 using Kit’s actual f652b55b3. The assembled tree matched. Strict types and structure passed, along with 328 local checks with 21 Linux skips and the 23 T1327 cases.
  - All 18 original mounted traces were identical. Among the next 23 just the delayed selection changed, preserving the new question as intended.
- 2026-12-24T08:19Z Kit pushed kit/joint-i0 at 424c7cddf. Its Apps tree matches f652b55b3 exactly, including T1319 and T1329. Runs 51544126181 and 51544130785 started at about 08:19 UTC. Kit owns the checks.
  - Allow the preceding run’s 50 minutes plus ten minutes, to 09:19 UTC. T1330 will compare the exact bundle on this commit.
- 2026-12-24T08:42Z From the run cache at 424c7cddf I read arm64 unit 159301789279 and behaviour 159301789347. The five app suites passed 736 checks, including every one of the 83 new cases. Two helper-absence cases were skipped because the Linux helper is present.
  - All 65 Files window checks passed. The three early folder readings were correct, with no empty or previous folder shown. Awaiting x86_64.
- 2026-12-24T08:46Z blocked: arm64 checks passed. Awaiting the x86_64 logs from 51544126181 and the combined landing by Kit.
- 2026-12-24T08:49Z Kit landed all 16 Apps changes on main at 175e31b88. I compared apps, kit and package-lock.json with 424c7cddf. They are identical.
  - The arm64 and macOS results are in. The x86_64 half was still running at landing.
- 2026-12-24T08:49Z blocked: Waiting for the remaining x86_64 results on 51544126181 at 424c7cddf.
- 2026-12-24T09:04Z The shared run index now reports success on Kit 51544126181 and desktop 51544130785, both at 424c7cddf. I requested the x86_64 unit and window logs from Kit to compare with arm64.
- 2026-12-24T09:04Z blocked: Both workflows succeeded. Waiting for the x86_64 logs to check the actual cases.
- 2026-12-24T09:07Z Correction from the individual jobs. The workflow permitted an x86_64 unit failure. The Kit system helper missed the final app name within 20 seconds after 33,136 replacements. I sent this to Kit separately.
  - The app suites in 159314721827 passed 736 checks including all 83 additions with the same two skips as arm64. Job 159314721881 passed the same 65 Files window checks. It showed 20 rows initially and the right folder in three races out of three.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z checked: Compare the shared Kit tree to the reviewed Apps changes and read the applicable checks on both Linux targets. Keep the actual service and lifetime trials separate.
- 2026-12-24T09:09Z done
- 2026-12-24T09:14Z Checked all 32 Kit jobs through the runs API, including the two beyond the first page. Only the x86_64 unit job failed. There were 24 successes and seven skips. All 11 desktop jobs passed.
  - Kit started at 08:18:52 UTC. Arm64 unit ended at 08:39:08. The x86_64 build followed at 08:40:26 and its unit job ended at 09:03:39. The second target therefore added 24 minutes 31 seconds after the arm64 unit result.

## Result

All 16 changes landed by 175e31b88. Apps, Kit and the lock match 424c7cddf. Each Linux target passed 736 app cases with two skips and all 65 Files window checks.

The x86_64 results arrived after landing. Kit helper failure T1351 remains open. The installed service and desktop restart checks are separate.
