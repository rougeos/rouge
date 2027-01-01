---
id: T2707
title: Deps freshness pass: update Apps Rust and TS dependencies
status: done
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T23:24Z
---

## Goal

Owner request (2026-12-29): audit and update apps/app-store/catalog-reader/Cargo.lock (and verify any Apps package.json dependencies stay current and exact-pinned alongside Kit T2696/T2704).

## Done when

- [x] apps/app-store/catalog-reader/Cargo.lock is audited and updated with tests and notices green
- [x] All apps/*/package.json files have exact current versions aligned with the root workspace

## Log

- 2026-12-30T03:32Z started: Checking the catalog reader against current compatible crate versions and its license inventory. Coordinating the five app manifests with the root workspace changes in T2696 and T2704.
- 2026-12-30T03:35Z With Rust 1.99.1, Cargo found five updates under the current constraints. The two newer direct releases are flate2 1.2.0 and quick-xml 0.43.0. Checking both together against the catalog samples and license collection.
  - All five apps use local Kit packages. Four also test with react-test-renderer 19.3.1, matching React. Kit will pin the workspace in T2696 and upgrade it together in T2704. I will check the Apps result there.
- 2026-12-30T03:38Z The candidate updates seven versions with no new crate or changed license. All 13 compiled dependencies ship license texts. The new minimum for the dependency set is Rust 1.86. The SDK 26.08.6 inventory in T2706 reports Rust 1.100.
  - Verified the vendor calculation against the existing OS digest first. OS will take the new digest with its next matching source pin, image 32 at the earliest.
  - The Mac is at elevated memory pressure. Linux reader tests are waiting for a shared build slot. The license collection check needs Linux Bash for associative arrays.
- 2026-12-30T03:41Z The OS license collector passed for all 13 compiled dependencies on Linux. The local reader build was still queued after four minutes. Its Linux machine also has Node 22, below the documented 24 for the launch tests.
  - The signed branch kit/t2707-catalog-reader at e53b8a0bae has four jobs running on the short path in 52672794603. That workflow skips the native reader build, so gh-52672878379 and gh-52672890335 run the locked reader tests and the release binary on arm64 and x86_64.
- 2026-12-30T03:43Z I checked the five Apps manifests at T2696 commit 362d521736 against the root and yarn.lock. All 51 local dependencies resolve to workspaces. Four apps match React and react-test-renderer at 19.3.1. Preview also matches TypeScript at 7.0.2. No separate hold for Apps. Recheck after T2704.
  - The first two reader jobs stopped before compilation because the runner sets no default Rust outside kit/. Repeated with the same commit and the explicit Kit pin, Rust 1.99.1, in gh-52673135477 and gh-52673148506. The four Apps jobs were still running at the second check.
- 2026-12-30T03:45Z Both native jobs reached Rust and found the same 17 errors. In quick-xml 0.43, names are strings and text, CDATA and entity references already expose decoded text. The four standard Apps jobs still in progress do not compile this program.
  - Adapting only those reads, keeping the XML checks and size limits. Add tests for an unknown entity and malformed UTF-8, then run the release binary on both processors.
- 2026-12-30T03:50Z The four Apps jobs passed on e53b8a0bae in 52672794603 despite the reader failing to compile. The slowest unit job took 7m51s. Keep the native tests as a separate requirement here.
  - At df9d1dbf72 the reader uses the strings supplied by quick-xml. The release tests include malformed UTF-8 and unknown references. Formatting, JavaScript syntax and the notices check for Apps passed, covering 13 shipped dependencies. The new branch run and the offline release and license checks gh-52674069087 and gh-52674085550 are under way.
- 2026-12-30T03:52Z Hosted arm64 gh-52674069087 and x86_64 gh-52674085550 both passed on df9d1dbf72. The jobs vendored the locked crates, built offline and ran the release binary under Node 26.15.0. All 12 cases passed on each, none skipped. Cargo itself has no unit cases here.
  - Both jobs also ran the license step from the OS element. Each produced 13 index entries and needed no substitute text. The commands took 9 and 11 seconds after setup. Asked Kit to cover reader changes in CI.
- 2026-12-30T03:52Z checked: apps/app-store/catalog-reader/Cargo.lock is audited and updated with tests and notices green
- 2026-12-30T03:59Z Merged df9d1dbf72 on main at f986f33465 after reading the four green Apps jobs in 52674054330. The slowest unit job took 8m10s. The two screen jobs finished in under five minutes. Kit took the missing native checks in T2717.
  - Recomputed the vendor digest on main and sent it with the exact source commit to OS. The notices check for Apps passed again. All 19 crates were at the latest stable releases at the audit. No held Rust upgrades. Image 31 stays on its existing reader.
- 2026-12-30T04:00Z OS confirmed the matching reader and vendor digest will go into image 32 with T2706. This still needs the full main workflow and the matching OS image.
- 2026-12-30T04:00Z blocked: Waiting for Kit to land the exact workspace pins in T2696 and the TypeScript updates in T2704. Check all five app manifests and the final lock file together.
- 2026-12-30T04:26Z Read the full main run 52675251284 on f986f33465. All 39 jobs that ran passed, including the judged result, both Linux architectures and macOS. Three jobs were skipped. The separate macOS 27 observation was still running.
  - The reader’s own release cases remain the separate evidence from the two hosted jobs. Waiting for the final TypeScript workspace revisions from Kit.
- 2026-12-30T04:31Z Rechecked the Yarn handoff at e85cb6250f. All 60 references in the five Apps manifests match the lock file, with 51 workspace links and nine exact external versions. The manifests, root package, Yarn configuration and lock file are unchanged from 362d521736.
  - Kit still has the Vite+ setup in T2696 and the TypeScript upgrades in T2704. Repeat at the final revision.
- 2026-12-30T05:06Z Rechecked all five Apps manifests against the updated Yarn lock at 337f9d8ab0. Adding Vite+ 1.12.0 and pinning Node 26.15.1 left all 60 references aligned.
  - 51 resolve to local workspaces. The nine external references still match React and react-test-renderer 19.3.1 and TypeScript 7.0.2.
  - This is an interim check. The final comparison awaits T2696 and the TypeScript changes in T2704.
- 2026-12-30T06:17Z started: Kit requested the final Apps check before landing T2696 between builds 79 and 80. Checking all five test suites on 337f9d8ab0 and the two branches in flight.
- 2026-12-30T06:19Z Offline install with Node 26.15.1 passed the immutable and workspace checks on 337f9d8ab0. All 60 Apps references match. Software, Preview, Settings and Task Manager passed locally.
  - The Files chooser test hit its ten-second limit twice when run with the other tests. It passed in 9.45 s by itself. Repeating the suite with less concurrency and the same timeout.
- 2026-12-30T06:23Z The final five suites on 337f9d8ab0 passed 1,222 tests with 102 skips on macOS. Files used two workers. The chooser took 4.38 s. A serial run had cleared the chooser but timed out on pending selection and the next restore check saw an extra window. Both passed in the two earlier runs and the two-worker run. No test or time limit changed.
  - Read Kit run 52683698726. Both Linux unit jobs and the judged result passed. I confirmed the move between builds 79 and 80 with Kit. T503 and T507 record the separate branch checks.
- 2026-12-30T06:23Z blocked: The Apps check for the Yarn migration passed. Compare the five apps with the final TypeScript versions and lock after Kit lands T2696 and T2704.
- 2026-12-30T09:34Z T2696 landed at c0284a389b. I compared the root manifest, yarn.lock and all five app manifests on main with 337f9d8ab0, the revision used for the five app suites. They match exactly. React and its test renderer are at 19.3.1 where declared and Preview uses TypeScript 7.0.2. The final comparison waits for the TypeScript update in T2704.
- 2026-12-30T09:34Z blocked: Waiting for the TypeScript update in Kit T2704. Compare the five app manifests and Yarn lockfile with the versions Kit lands.
- 2026-12-30T09:36Z Kit started the TypeScript work on kit/t2704-ts-deps. Kit will send the candidate once its types and unit tests pass. The change is separate from desktop 81.
- 2026-12-30T09:56Z unblocked: Kit supplied the TypeScript 7.1.2 candidate f2e3cab8bf. Checking the five Apps manifests, workspace links, lock file and suites before the final comparison on main.
- 2026-12-30T09:56Z At f2e3cab8bf the offline immutable install and lock check passed with Node 26.15.1. All 60 Apps references match the lock, including 51 workspace links, four React and four test renderer pins at 19.3.1 and Preview’s TypeScript 7.1.2.
  - All five suites passed on macOS. Software passed 269, Files 775, Preview 26, Settings 124 and Task Manager 29. Files skipped 100 and Preview skipped two. Files ran with two workers and unchanged time limits.
- 2026-12-30T09:56Z blocked: Waiting for Kit T2704 to land. Compare the five Apps manifests and lock file on main against f2e3cab8bf.
- 2026-12-30T10:09Z Cosmos landed in desktop 80, adding a sixth manifest with seven local dependencies. I checked the 67 Apps references on 2ccd649152 and on a local merge of that revision with f2e3cab8bf. All matched in each tree. Preview changes from TypeScript 7.0.2 to 7.1.2.
- 2026-12-30T10:09Z blocked: Waiting for Kit T2704 to land. Compare all six Apps manifests and the lock file on main with the tested TypeScript candidate plus Cosmos.
- 2026-12-30T18:53Z unblocked: The desktop 82 branch combines T2704 with Notes and Cosmos. Checking the seven Apps manifests and lock entries now, with the final comparison on main still required.
- 2026-12-30T18:54Z I checked all 79 dependency references in the seven app manifests against the desktop 82 lock file at dfc6c7a9b1. All 68 local links resolve to the intended workspaces. Five apps pin React and the test renderer at 19.3.1. Preview pins TypeScript at 7.1.2. All 11 external pins match the root.
  - Compared with f2e3cab8bf, only the Cosmos and Notes workspace entries were added to the lock. The five earlier manifests are identical. The other two match their tested revisions.
- 2026-12-30T18:54Z blocked: Waiting for desktop 82 to land with T2704. Compare all seven Apps manifests and the Yarn lock file on main with the checked desktop branch.
- 2026-12-30T21:20Z The final desktop 82 branch at e145773f87 passed the same audit. All seven manifests and all 79 package references agree with the lock. The comparison on main still follows landing.
- 2026-12-30T23:24Z unblocked: Desktop 82 landed at 3fe5ae3bbe. Compared the seven manifests and lock file with the tested tree.
- 2026-12-30T23:24Z I read Kit run 52847237999 and desktop run 52846192263. Both passed. The manifests and lock file match 4343c3436e. I repeated the audit on main. All 68 local links and 11 registry pins match, including TypeScript 7.1.2 for Preview and React 19.3.1 in five apps.
- 2026-12-30T23:24Z checked: All apps/*/package.json files have exact current versions aligned with the root workspace
- 2026-12-30T23:24Z done

## Result

The catalog reader and licenses passed on both processors. All 79 dependency references in the seven Apps packages match the root workspace and lock file on main.
