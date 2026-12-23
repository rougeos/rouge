---
id: T813
title: Settings — Reconcile app, file and account sizes before displaying storage totals
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T15:03Z
parent: T802
---

## Goal

Build the read-only accounting behind T802 independently of the design. Use OS T803 measurements and generated reports. Derive the account bar and ranked app and personal file totals from one consistent report.

Keep programs, shared runtimes, account data and cache savings distinct. A missing or contradictory reading must never become zero, free space or a claim that a person can reclaim it.

## Done when

- [x] Check the complete, incomplete and combined examples with T802. Cover sparse files, repeated names, removed apps, shared runtimes, inconsistent and missing measurements, and a disk that reports assigned space as used.
- [x] Document a small read-only boundary with T803 and verify the independent calculation on both architectures. Do not read anyone’s home folder or choose a privacy policy.

## Log

- 2026-12-23T12:31Z started: Agreeing on the existing T802 generated report with the Settings agent. This is a separate read-only calculation. No account scans, access policy or design changes.
- 2026-12-23T12:33Z Agreed the input and output types with T802. One report ranks measured bytes and supplies the account bar. App totals require a complete inventory and matching private usage. Large-file examples do not add up to the whole folder.
  - The T803 account service will decide which totals it supplies. A combined reading has no individual rows. Access rules remain with T805.
- 2026-12-23T12:36Z The generated T802 combined, individual and incomplete examples match the accounting result field for field after projecting to the design’s types. TypeScript accepted that projection. Seven focused Node cases passed.
  - OS T807 reports an app’s installed files and shared runtimes separately. Two versions can count the same installed file twice. Those estimates do not divide the disk and cannot justify a savings claim.
- 2026-12-23T12:37Z checked: Check the complete, incomplete and combined examples with T802. Cover sparse files, repeated names, removed apps, shared runtimes, inconsistent and missing measurements, and a disk that reports assigned space as used.
- 2026-12-23T12:37Z Signed f6c6e2e392397a914a8e9fa6476654ed87e31d77 on local kit/t813-storage-accounting. The only files are storageReport.ts and its Node checks. No package, service or design changes.
  - Strict types and all nine arm64 Mac checks passed. The T802 app total is 74 GB, including 64 GB of private data and 10 GB of programs. The 12 GB shared estimate stays outside that total. When T807 has no shared figure it remains absent. Incomplete and contradictory measurements do not become savings.
  - Across 31 warm calls, the median for 6 apps and 6 files was 0.020 ms. For 512 apps and 12,000 generated files the median was 3.83 ms, p95 32.64 ms. These are calculation times on the shared Mac, excluding data collection and display. Compute once per fresh report.
  - The local Node binary is arm64 only. x86_64 remains for the coordinator’s shared check.
- 2026-12-23T12:40Z Signed follow-up edd4e93938ab4fc07772559d6f4b9790a65e2274 adds the Settings test script agreed with T498 so the shared Linux jobs can discover these checks. Dependencies and previews are unchanged.
  - npm test --workspace @rouge-apps/settings --if-present discovered and passed all nine on arm64 macOS in 302 ms. Node warned that the package has no explicit module type. Branch merges cleanly with current origin/main.
- 2026-12-23T12:40Z blocked: Waiting for Apps review and the shared two-architecture Linux run. The existing T802/T498 integration package already includes this script. Use its version for the one package conflict.
- 2026-12-23T12:40Z blocked: Reviewed edd4e9393. All nine generated cases passed on the Mac. The test script is present for the shared Linux checks. Sent the signed branch to Kit.
- 2026-12-23T12:52Z Confirmed this change is in Kit workflow 51336207434 at 4e8b98695. Both Linux architectures requested. Check results by 13:19 UTC if still outstanding.
- 2026-12-23T13:17Z The ARM64 job in 51336207434 found and passed all nine Settings checks, including sparse files, missing measurements, an already allocated disk and keeping shared runtimes separate. Waiting for x86_64.
- 2026-12-23T13:19Z blocked: Arm64 passed. At the 13:19 UTC deadline the x86_64 build in 51336207434 was running after the ARM jobs. Asked Kit once for all three tasks. The real copy operation is separate in T800.
- 2026-12-23T13:19Z blocked: The storage calculation passed all nine cases on arm64. Waiting for the x86_64 jobs in 51336207434. Live measurements remain separate in OS T803.
- 2026-12-23T13:23Z unblocked: Checking a separate generated handoff from OS T807 to the Kit List reader to the reviewed Settings calculation. No live service access. Hosted x86_64 remains separate.
- 2026-12-23T13:23Z T807 List returns one active Flatpak per ID, preferring the account copy over the image. Program disk is required. shared_disk covers account runtimes and extensions only. Neither field identifies retained data, a reinstall, all installed branches or desktop apps. Comparing generated cases against T817 and T813 in an isolated fixture.
- 2026-12-23T13:24Z Nine generated handoff checks passed in build/t813-boundary on the local arm64 Mac. Used the T807 List example at 64cab202c, T817 appsService.list.read at ec81df9d1 and T813 storageReport at edd4e9393. The generated measurements concern only the current account. No service connection, live usage or policy decision.
  - Program disk of 12,582,912 bytes plus 10 private and 15 retained gave 12,582,937. The separate 2,469,606,195 shared bytes did not affect this total or the account bar. Both measured zeros survived. Missing disk rejects List. Missing shared_disk stays unknown. Missing private or retained sizes withhold totals and cache savings.
  - The caller must establish inventory completeness before passing rows. List lacks desktop programs, retained data and inactive versions. With the example program and appData of zero, passing an empty array falsely reports no program bytes while omitting apps withholds the total.
  - T817 preserves place, source and image presence. T813 cannot recover them once omitted. A direct ID pairing gave the same 12,582,922 bytes for an image copy, an account copy over it and a replacement source with 10 private bytes. Keeping both duplicate rows suppresses totals. List offers no installation marker to distinguish a same-build reinstall.
  - The ownership and scope of program readings still need T803. Hosted checks of T813 arithmetic do not exercise this handoff.
- 2026-12-23T13:25Z blocked: Generated List and Settings boundary review is complete. Waiting for coordinated x86_64 results, with live account measurements separate in T803.
- 2026-12-23T13:26Z OS confirmed T803 will report complete, partial or unmeasured coverage with reasons for programs, app data, caches, retained data and shared runtimes. Settings can total each complete part. It must keep unmatched bytes separate.
  - An account program and its image copy can coexist. Show their locations and which copy starts. The T813 calculation accepts reconciled input. The service fields and live conversion will follow the T803 proposal.
- 2026-12-23T13:36Z blocked: Held edd4e9393 after the OS clarification. It adds installed estimates to allocated data. The example 10 GB plus 64 GB cannot be presented as a single amount of disk usage. Commissioned the T831 correction and new tests. The current shared run covers only the earlier calculation.
- 2026-12-23T13:37Z unblocked: Correcting the independent calculation with the T803 clarification and T831 generated cases on a new, isolated branch. The earlier hosted results cover only the old arithmetic.
- 2026-12-23T13:38Z Reproduced the old mixed result at edd4e9393. A generated estimate of 40 and allocated app data of 55 produced 95 in the summary. The app holding 30 appeared as 70. Both assertions failed before the correction in build/worktrees/apps-t813-coverage/build/mixed-before.log.
- 2026-12-23T13:41Z The corrected generated 40 and 55 case now keeps them separate, with 30 allocated to the active app. All 13 focused checks passed in the first local run. The T802 example reports 64 GB of app data, 10 GB of estimated account programs and 12 GB of shared runtimes separately.
  - With 30 active, 25 retained and 15 unmatched, the account bar uses 70. With a partial program list still identifying the active copy, retained is unknown and 40 is unmatched. A separately supplied whole total survives invalid detail.
- 2026-12-23T13:43Z Signed local bf60189f5 on kit/t813-storage-coverage from edd4e9393. Two additional failures caught and corrected during review. Duplicate starting references cannot make a conflicting image start look unique. An extra row total cannot supply a missing cache reading.
  - Strict TypeScript, whitespace and all 14 scoped generated checks passed on arm64 macOS. Node warned about the existing package module type. No UI, service, access policy or package change. No push. Only the earlier calculation has hosted evidence. T802 may rank allocated rows separately from installation estimates.
- 2026-12-23T13:43Z blocked: Awaiting Apps review and verification of the corrected calculation on both Linux targets. The T803 service boundary remains separate.
- 2026-12-23T13:44Z blocked: Reviewed bf60189f5 and requested both Linux targets in the next shared check. The 14 generated cases passed locally. Account usage now excludes installation estimates and counts private data once. The older hosted results cannot qualify this revision.
- 2026-12-23T13:51Z blocked: Verified the corrected calculation from bf60189f5 in 51347768497 on 496e61942. Both Linux architectures requested. Check by 14:48 UTC.
- 2026-12-23T13:56Z Kit combined the matching revisions in run 51348775704 at 5f027db1a. Verified the commits in that run. Check the two Linux results by 15:03 UTC. This replaces the separate deadlines.
- 2026-12-23T14:07Z Verified inclusion in Kit run 51351437019 at 7660310d6. Check both Linux results by 15:16 UTC. This replaces the earlier deadline for this work.
- 2026-12-23T15:03Z The read-only input in storageReport.ts takes one account snapshot, personal file measurements and the inventory with its completeness. T803 supplies only permitted totals for other accounts. Keep missing values explicit. Program size estimates stay separate from allocated private bytes and the account bar.
  - I verified the files on main at 75adced0b against 496e61942. All 14 Settings cases passed on each Linux architecture in 51347768497.
- 2026-12-23T15:03Z checked: Document a small read-only boundary with T803 and verify the independent calculation on both architectures. Do not read anyone’s home folder or choose a privacy policy.
- 2026-12-23T15:03Z unblocked: Read both Linux logs and verified the signed merge.
- 2026-12-23T15:03Z done

## Result

Landed in 75adced0b. Settings can rank measured data and reconcile account totals. Live OS readings remain with T803, visibility with T805 and the page with T802.
