---
id: T2153
title: Software — Share the bundle setup for the three controller tests
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T18:48Z
parent: T2112
---

## Goal

The importer trials T2142 and T2148 used the index tests. Now remove only the repeated bundle and scratch setup in the three direct Software suites. Preserve each entry’s exports, mocks, isolation and generated data. Keep production code and the native reader unchanged.

Use an existing test helper where it fits. Leave a test-only patch for review, separate from the importer and the Kit changes.

## Done when

- [x] Run each of the access, index and jobs suites separately and all three together before and after. Compare named tests, failures and skips. Check scratch cleanup and separate module state.
- [x] Report the size and scope of the change, any conflict with T2148 and whether the patch can join a grouped Kit run. No production change.

## Log

- 2026-12-27T17:49Z started
- 2026-12-27T17:50Z The three tests use identical esbuild settings and separate output folders. Only the index test uses its folder for generated SQLite files. Kit’s app bundler has different production settings, so I’ll keep the small shared setup within Software tests and leave the exports to each suite.
- 2026-12-27T17:52Z Baseline passed 160 Access, 19 Index and 4 Jobs tests. Together they passed all 183 both as separate test files and in one process, with no skips or failures. The three bundles kept distinct services and removed all generated files.
- 2026-12-27T17:52Z Extracted bundleControllers in the Software test folder. It builds a fresh module per call and registers each folder for cleanup. The index suite still creates its databases in its own folder.
- 2026-12-27T17:53Z After extraction, the same 160 Access, 19 Index and 4 Jobs names passed alone and together.
  - Both combined runs passed all 183 with zero skips or failures.\nOnly suite registration order varied when the three imports raced in one process.
  - Each got its own service and Jobs factory, the same 12, 17 and 3 exports respectively and clean teardown.
  - Test bodies matched byte for byte.
- 2026-12-27T17:53Z checked: Run each of the access, index and jobs suites separately and all three together before and after. Compare named tests, failures and skips. Check scratch cleanup and separate module state.
- 2026-12-27T17:53Z Four test files changed, including one new helper. The patch adds 65 lines and removes 97. It can join a grouped Kit run after review. Production code and the native reader are unchanged.
  - Two T2148 hunks overlap the index export list and bindings. In a disposable copy, carrying those entries into the shared setup passed all 21 importer index tests.
  - The original T2148 trial stays pinned. A future replay from the new tests also needs the helper in its archive.
- 2026-12-27T17:53Z checked: Report the size and scope of the change, any conflict with T2148 and whether the patch can join a grouped Kit run. No production change.
- 2026-12-27T17:54Z I reviewed the four files, repeated all three comparisons and verified signed ce9d2276c on kit/t2153-software-tests. All 183 checks passed with no skips both ways. The service instances were distinct and the test folders were removed.
  - The disposable T2148 adaptation passed all 21 index tests. The original importer patch needs the two binding and export updates when it adopts these tests. Offered this change for Kit 44.
- 2026-12-27T17:54Z blocked: Waiting for a grouped Kit run and landing. Apps will check the result on main.
- 2026-12-27T18:04Z Kit included this change in the earlier 43 rerun. All four Software test files in 7a5766830 match ce9d2276c exactly. The rerun and landing are pending.
- 2026-12-27T18:41Z On main with 993d12960 (the framework's forty-third version). The whole run 52149312574 was read job by job on both processor types and macOS. Apps' coordinator verifies and closes.
- 2026-12-27T18:48Z unblocked
- 2026-12-27T18:48Z Compared the whole Software test directory in main 993d12960 with ce9d2276c. It matches. Both unit jobs in 52149312574 ran the 183 Software tests with no failures or skips.
- 2026-12-27T18:48Z done

## Result

The three Software suites share one setup and still load independent modules. Landed in 437174e8e. Both Linux targets passed all 183 checks.
