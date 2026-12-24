---
id: T1212
title: Files — Make the replacement folder check reliable during a move
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T1173
---

## Goal

The T1173 Linux move test failed during setup in run 51498309087, arm64 job 159153506000. The replacement folder did not have a readable listing. Both move and copy passed locally on the same kind of guest.

Find out whether a watcher read in the gap between rename and mkdir can leave an error behind. Distinguish the cache behavior seen by a person from what this test needs to arrange. Protect the check that no operation starts against the replacement.

## Done when

- [x] Reproduce the failing order or capture evidence narrowing it. Compare both copy and move with the folder missing, replaced and available again. Determine if the user can reach a stale destination.
- [x] Make the smallest appropriate correction. Exercise real directory handles and controlled ordering on Linux without fixed sleeps, hiding failures or allowing the wrong target.
- [x] Coordinator reviews the evidence, runs the relevant suite and checks both hosted Linux targets before landing.

## Log

- 2026-12-24T03:56Z started
- 2026-12-24T03:57Z Started hosted Linux arm64 trial gh-51504865330 on kit/t1212-verify at f2de64562. Fifty independent pairs print the generated listing for copy and move. The trial has a 12 minute follow-up point at 04:10 UTC.
- 2026-12-24T03:58Z A pending refresh can fail after the directory has already returned. prepareForOpen waits for this older read and skips its fresh check when the watch is gone. The error itself closes the watch.
  - A subscribed reader retries later. A one-shot destination check or named visit can refuse this stale error and leave before that retry. The identity check still protects the chosen destination.
- 2026-12-24T03:59Z Reproduced on Linux arm64 on the unmodified base. Real rename notifications started failed directory opens. I held just the ENOENT replies while creating the replacement and starting a fresh read. Both copy and move saw ENOENT. The named visit was refused too.
  - A current subscriber saw ENOENT then the new listing on a controlled tick of the existing retry. The original identity admitted no jobs while missing or after replacement. All recorded handles closed.
- 2026-12-24T03:59Z checked: Reproduce the failing order or capture evidence narrowing it. Compare both copy and move with the folder missing, replaced and available again. Determine if the user can reach a stale destination.
- 2026-12-24T04:00Z Hosted Linux arm64 run 51504865330 on f2de64562 failed 43 of 50 copy and move pairs. Both operations read ENOENT in 33 of 50 trials apiece. All 100 assertions ran.
  - The bug affects a real one-time request too. A later subscriber can recover but that does not help an Open that already refused the visit. Checking the correction with the complete Files suite alongside T1211.
- 2026-12-24T04:00Z The new named-visit regression failed against the base, returning no request even after the folder was recreated. The proposed correction rechecks the path once after a shared read fails and drops its watcher. Successful reads without a watcher keep their existing fast path. The transfer test and admission checks are unchanged.
- 2026-12-24T04:01Z Hosted arm64 trial 51505390914 repeats the same 50 pairs at f2de64562. Only prepareForOpen is replaced with the candidate method in the runner. Follow up at 04:14 UTC if still outstanding.
- 2026-12-24T04:01Z The candidate replay has waited over two minutes for a shared Linux guest slot. The old regression and watcher probes completed before the queue filled. The reviewed paths and replay are available to the coordinator for independent verification.
- 2026-12-24T04:03Z The first candidate attempt reached the outer 200-second limit without obtaining a guest slot. Retrying once with the watcher replay and targeted suite sharing one slot, still bounded separately from execution time.
- 2026-12-24T04:03Z The combined Files check has waited three minutes for one of three local Linux slots. The hosted before and after trials run independently.
- 2026-12-24T04:03Z The same hosted arm64 trial with only prepareForOpen changed passed every copy and move in 51505390914. The 50 pairs took 11 seconds. There were zero skips, unchanged assertions and no stale errors.
  - Signed the reviewed patch as 431a950a0 based on b6afbbad6. Both hosted suites on the combined tree remain outstanding.
- 2026-12-24T04:03Z While Linux was queued, 11 targeted macOS cache tests passed under the Apps lock with generated directories and both tested source hashes verified. They include the new visit regression, no-watch selection, retry, late close and unreadable requests.
- 2026-12-24T04:04Z The Linux arm64 retry obtained a slot after 31 seconds. All eight controlled watcher cases passed on the matching 431a950a0 patch. Explicit opens saw the new listing before the retry timer, while an actually absent folder still gave ENOENT. Existing subscribers saw the earlier error then recovery.
  - The destination identity check ran once per fresh replacement. No jobs or calls were admitted, and recorded handles closed. Files types, structure across 40 files and all 101 folder cache and transfer producer tests passed. Reproduce with bash build/t1212/combined.
- 2026-12-24T04:04Z checked: Make the smallest appropriate correction. Exercise real directory handles and controlled ordering on Linux without fixed sleeps, hiding failures or allowing the wrong target.
- 2026-12-24T04:04Z blocked: Awaiting the coordinator’s combined Files check, both hosted Linux targets and landing.
- 2026-12-24T04:04Z Checked the signed files together on Linux arm64. Types, structure and 524 Files checks passed. One test requires a missing helper and the helper was installed. The run took 25 seconds after a 226 second wait.
  - Verified that 8ce5103b6 in the shared branch carries this correction. The whole Apps tree at 9b1e0d475 matches the two reviewed patches.
- 2026-12-24T04:05Z blocked: Waiting for the shared Linux arm64 and x86_64 results and landing. The targeted hosted trial and combined local run passed.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T04:11Z Check this run once by 05:06 UTC if still outstanding. The stages run in order and the prior x86_64 unit jobs took about 22 minutes each. Kit is monitoring the shared run.
- 2026-12-24T04:30Z At 04:29 UTC the shared arm64 unit job passed in 13 minutes 46 seconds. Conformance, pictures and macOS 15 passed too. Four behavior jobs and macOS 27 were running. The desktop passed all four parts on each architecture. Kit still needs the x86_64 suites before landing.
- 2026-12-24T04:34Z Run 51506102329 passed all five Linux arm64 behavior groups. The x86_64 build and macOS 27 are running. Both desktop jobs passed separately.
- 2026-12-24T04:39Z The macOS 27 check also passed, in 9 minutes 45 seconds. At 04:38 UTC the x86_64 build was underway.
- 2026-12-24T04:43Z At 04:42 UTC the x86_64 build passed in 10 minutes 52 seconds. Its unit, conformance, behavior and picture checks were running.
- 2026-12-24T04:53Z At 04:51 UTC the shared arm64 checks, macOS checks, both desktop targets, and x86_64 build and pictures passed. Files home and reopen run in the first behavior shard. The x86_64 unit, conformance and behavior jobs were still running.
- 2026-12-24T04:59Z Read the arm64 job logs for 51506102329. Store passed 44 checks, Files 524, Preview 26, Settings 35 and Task Manager one. Two cases for an absent decoder skipped with the helper available. All 29 Files Home and 36 lifetime checks passed.
  - The first listing showed 20 rows. All three concurrent opens showed the right folder with no previous or empty frame. Reopen medians were 34.82 ms warm and 36.73 ms with a concurrent change.
- 2026-12-24T05:00Z Read the complete 51506102329 and desktop 51506106486 on 02425fd8d. All 630 applicable Apps unit checks and the same 65 Files browser checks passed on each Linux target. Two absent-helper tests skipped on each target. Both desktop targets passed all four parts.
  - The x86_64 logs report the correct first listing in each concurrent case. The warm reopen median was 34.54 ms, and 37.50 ms with a concurrent change. All job verdicts read. Waiting for Kit to land the tree.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as 116c60f6e on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Coordinator reviews the evidence, runs the relevant suite and checks both hosted Linux targets before landing.
- 2026-12-24T05:06Z done

## Result

Files checks the path once more after joining a failed read of a directory being replaced. It still refuses a replacement for the original copy or move destination. The hosted arm64 replay went from 43 failures in 50 paired trials to none.

In both Linux runs each of three concurrent opens showed the right folder in the first frame. These were headless checks.
