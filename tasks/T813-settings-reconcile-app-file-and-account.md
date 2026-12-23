---
id: T813
title: Settings — Reconcile app, file and account sizes before displaying storage totals
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:52Z
blocked: Reviewed edd4e9393. All nine generated cases passed on the Mac. The test script is present for the shared Linux checks. Sent the signed branch to Kit.
parent: T802
---

## Goal

Build the read-only accounting behind T802 independently of the design. Use OS T803 measurements and generated reports. Derive the account bar and ranked app and personal file totals from one consistent report.

Keep programs, shared runtimes, account data and cache savings distinct. A missing or contradictory reading must never become zero, free space or a claim that a person can reclaim it.

## Done when

- [x] Check the complete, incomplete and combined examples with T802. Cover sparse files, repeated names, removed apps, shared runtimes, inconsistent and missing measurements, and a disk that reports assigned space as used.
- [ ] Document a small read-only boundary with T803 and verify the independent calculation on both architectures. Do not read anyone’s home folder or choose a privacy policy.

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
