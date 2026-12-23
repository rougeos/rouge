---
id: T903
title: Files — Check saved selections through the Linux app entry point
status: done
owner: t903-files-proof
area: apps
created: 2026-12-23
updated: 2026-12-23T17:23Z
parent: T785
---

## Goal

The Files entry point omits the Kit identity lookup used in the T785 tests. A window can save a name without the evidence needed to highlight it on restart. Check the real application path with the native lookup.

Keep ordinary launches fresh. A trusted desktop key still belongs to T423 and T426. Never infer a key from a path, the last window or a command line.

## Done when

- [x] Exercise the actual startup path on generated Linux folders. Save a selection, then reopen it with a supplied test key. Keep a matching item selected and clear the selection on replacement or missing evidence.
- [x] Measure the extra work for 1, 100 and 12,000 selected names, including the native query. Keep selection responsive. Exercise late results during navigation and quit.
- [x] Review the entry point and performance evidence before enabling the change. Check both Linux architectures and record which part still requires desktop support.

## Log

- 2026-12-23T15:59Z started: Tracing main startup and the exact selection restore contract before preparing a generated-folder trial.
- 2026-12-23T16:01Z T785 deferred the startup binding while Kit T794 was pending. The lookup is now present. Files still injects it only in checks and uses no lookup in an ordinary launch.
  - Trialling the production startup path with generated Homes. A trusted test key can reopen a window. A normal activation must create a fresh key.
- 2026-12-23T16:03Z In the isolated branch Linux startup now defaults to Kit identifyEntries. Main still supplies no key. A new launch check imports main.tsx with a generated Home, reads the separate SQLite connection and compares saved bytes to Kit.
  - On macOS 17 startup cases passed, including delayed navigation, quit and an unavailable identity. The Linux-only startup case was skipped. Native evidence remains outstanding.
- 2026-12-23T16:05Z Strict Files typecheck passed. Launch, window state, navigation and folder cache checked on Mac with 75 passes and 20 platform skips.
  - Separate local rehearsal with synthetic 40-byte tokens over a generated 12,000-file directory. For 1 / 100 / 12,000 selected names, median synchronous update was 0.38 / 0.32 / 4.62 ms. Through the second SQLite commit was 2.36 / 2.59 / 18.72 ms. With 12,000 pending, navigation returned in 1.47 ms and quit in 1.16 ms.
  - These are provisional controller timings, excluding native dispatch and rendering. No Linux comparison or frame-rate claim.
- 2026-12-23T16:09Z Kit identified 1fb2b3752 for the matching hosted module. Preserved the original patch, then replayed it on that joint base. Signed 0c2fc9c4c locally on kit/t903-files-proof. Only Files startup, launch checks and README changed. No Kit build inputs changed.
  - The same Files patch applies cleanly to main d8c154a1a. Strict typecheck and four focused test files passed locally on both bases. Joint passed 83 and skipped 22 platform cases. The generated harness retained the Mac startup refusal.
  - A separate combination with T891 needs provisionData(home) before the two new database opens. The change was prepared separately and 22 launch checks passed with one Linux skip.
- 2026-12-23T16:09Z blocked: Waiting for coordinated Linux trials of 0c2fc9c4c with the matching Kit module on arm64 and x86_64. The Apps coordinator owns dispatch and review. Native proof, timings and the final Kit run remain outstanding.
- 2026-12-23T16:10Z Reviewed the startup change and tests. Verified the signed commit 0c2fc9c4c on kit/t903-files-proof.
  - The arm64 trial gh-51377809863 uses the matching modules from 51375569159. Check by 16:21 UTC. The joint workflow needs to supply an x86_64 module before its trial can follow.
- 2026-12-23T16:11Z Read the arm64 output of gh-51377809863. All 24 passed on the checkout volume with j2’s native module. Files main saved the actual identities. A supplied key restored only the edited-in-place file. The replacement and missing file stayed clear. Normal activation opened a fresh window.
  - For 1, 100 and 12,000 selected names the median synchronous updates took 0.17, 0.21 and 3.10 ms. Through the second SQLite commit they took 0.89, 1.40 and 37.55 ms. The largest proof occupied 660,985 bytes. Kit took 18.44 ms including dispatch, then Files took 10.69 ms to commit the result.
  - Navigation returned in 0.31 ms and quit in 3.25 ms with 12,000 pending. This exercises a headless host with generated files. T423 and T426 still own real keys. Sent 0c2fc9c4c to Kit for a joint run. The x86_64 trial remains outstanding.
- 2026-12-23T16:12Z checked: Exercise the actual startup path on generated Linux folders. Save a selection, then reopen it with a supplied test key. Keep a matching item selected and clear the selection on replacement or missing evidence.
- 2026-12-23T16:12Z checked: Measure the extra work for 1, 100 and 12,000 selected names, including the native query. Keep selection responsive. Exercise late results during navigation and quit.
- 2026-12-23T16:12Z blocked: Awaiting an x86_64 build with matching modules, then the native trial and joint workflow review. Check 51375569159 by 17:06 UTC.
- 2026-12-23T16:30Z The Files tree in 2b074cd70 matches 0c2fc9c4c exactly. The separate x86_64 trial combines this with provisioned app data in 22da54855. No matching binaries were available, so gh-51382017841 builds its own.
- 2026-12-23T16:30Z blocked: Waiting on joint 51380399829 at 2b074cd70 by 17:28 UTC and the separate x86_64 trial gh-51382017841 by 16:46 UTC.
- 2026-12-23T16:37Z Read gh-51382017841 on x86_64 at 22da54855. Supplied-key restoration, replacement and deletion passed with native identity reads and SQLite. The 56 launch and state checks had no skips.
  - For 1, 100 and 12,000 selected names, median synchronous updates took 0.08, 0.13 and 1.91 ms. With proof committed, totals were 0.58, 0.96 and 31.46 ms. Navigating took 0.21 ms and quitting 2.12 ms with 12,000 pending. These use the trial data folder. Desktop key delivery is still separate.
- 2026-12-23T16:37Z blocked: Native trials passed on both Linux architectures. Waiting on both results in the joint 51380399829 at 2b074cd70 by 17:28 UTC.
- 2026-12-23T16:54Z blocked: On main in fa847cdbf. Verified the Apps sources match 2b074cd70 in run 51380399829. The arm64 app suites passed. Waiting for the x86_64 result by 17:28 UTC before closing this check.
- 2026-12-23T17:23Z unblocked: Checked the two unit logs from 51380399829 at 2b074cd70 against the Apps files on main.
  - The five app suites passed 326 checks per Linux target. Two checks for a missing decoder skipped because it was present.
  - The x86_64 job failed in the separate Kit app-name monitor. Kit confirmed the five-second delay is tracked in T937.
- 2026-12-23T17:23Z checked: Review the entry point and performance evidence before enabling the change. Check both Linux architectures and record which part still requires desktop support.
- 2026-12-23T17:23Z done

## Result

At fa847cdbf Files saves and rechecks native item identities on Linux. The 12,000-selection trials took 37.55 ms on arm64 and 31.46 ms on x86_64 through proof commit.

Reopening still requires a supplied window key. The desktop work is in T423 and T426.
