---
id: T567
title: CI: an image job that is cut or fails late keeps what it built
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-23T02:57Z
---

## Goal

On 2026-12-22 main's x86_64 image job built for five hours from an empty cache and was cut by its time limit before it had saved the kernel, our own elements and the pieces freedesktop-sdk's cache cannot serve (task T538, run 51089909796).

The saves after the main build step already run when that step fails. They do not run when the job is cut, and the freedesktop-sdk pieces are measured and saved only after a build that succeeded.

A cut or a late failure of that job must lose minutes, not hours: what the build step had finished is saved either way.

## Done when

- [x] The image job's main build step has a time limit of its own, below the job's, so that a build that runs too long ends as a failed step with time left for the saves
- [x] The saves of the kernel, of our own elements and of the freedesktop-sdk pieces built here run after a build step that failed or ran out of time, and a save of part of the pieces never stops the rest from being saved by a later run
- [x] What a step's own time limit does to the steps after it is read in GitHub's documentation, not assumed, and written in os/docs/ci.md with the limits chosen and why
- [x] Seen in a run: a build step that fails late still saves (the first real failure after this lands is read for it)

## Log

- 2026-12-22T19:05Z started
- 2026-12-22T19:13Z Read: base.yml's image steps, own-cache and own-cache.py, gh-cache, the products and variant jobs, kernel.yml; GitHub's pages on workflow syntax, cancellation, contexts, expressions and dependency caching, and the runner's StepsRunner.cs.
  - Found: the save of our elements (save-own) has no status function, so GitHub adds success(): it never ran after a failed build, though its export did.
  - Found: a step cut by its own limit is marked failed by the runner (source; the docs do not say). The bst container runs as root under sudo and may outlive the runner's signals.
  - Measured (run 50741342183, x86_64): the steps after Build took about 5 min with an fdsdk-all export; run 51089909796: 134 min before Build in a cold x86_64 job.
- 2026-12-22T19:17Z Committed 94090075 on base/cut-saves (from origin/base/next b4c94e60), signed, not pushed. Changes in base.yml and os/docs/ci.md:
  - The build step's own limit: the job's (now matrix.minutes: 360 x86_64, 300 aarch64) less the minutes since the job began, less 25 for the saves; 201 min for a cold x86_64 job at 134 min. The variant job the same against its 300.
  - After a build step that failed or ran out of time, a BuildStream container still running is stopped, then the kernel, our elements and the fdsdk pieces are saved; never in a cancelled job. save-own had no status function and never ran after a failed build.
  - Our elements and the kernel: an entry missing any element of its list is saved as KEY-partial-RUN-ATTEMPT, so no later run takes it for the whole. The fdsdk entry is cumulative and run-named, so safe as it is. fdsdk-all stays success-only.
  - The products job fails when the image job's build step did not succeed, instead of building for hours.
  - Checks: YAML parse ok; actionlint (container, no shellcheck) clean before and after; ci-plan self-test, test_harness (40 tests), lab-tag self-test all pass.
  - Not ticked: the four Done-when items are one line in the file; the first three are true, the last (seen in a run) is not.
- 2026-12-22T19:19Z checked: The image job's main build step has a time limit of its own, below the job's, so that a build that runs too long ends as a failed step with time left for the saves
- 2026-12-22T19:19Z checked: The saves of the kernel, of our own elements and of the freedesktop-sdk pieces built here run after a build step that failed or ran out of time, and a save of part of the pieces never stops the rest from being saved by a later run
- 2026-12-22T19:19Z checked: What a step's own time limit does to the steps after it is read in GitHub's documentation, not assumed, and written in os/docs/ci.md with the limits chosen and why
- 2026-12-22T19:19Z Coordinator: read the agent's commit 94090075 on base/cut-saves (workflow +125 -37, the CI notes +60; signed, not pushed). Accepted as built, larger than asked for reasons I agree with:
  - the build step's limit is what is left of the job's time less 25 minutes, not a fixed number, since the time before it varies from 5 to 134 minutes;
  - a save after a build that did not succeed goes under KEY-partial-RUN when an element of its list is missing, so a part is never taken for the whole;
  - a real fault found on the way: the save of our own elements had no status condition and so never ran after a failed build, though its export did;
  - the products job no longer goes on building for hours after an image job whose build step failed;
  - a finding: a fully cold x86_64 job cannot finish inside the six hours a hosted runner allows at all (the build step alone was 197 minutes before Node was added), so from empty it takes two runs, the first cut in its build step with its work saved.
  - Not seen in any run: the outcome a cut step really gets, the expression for the step's limit at run time, the partial keys restoring. So it does not go to main untested: once the combined run has saved its x86_64 entries, one warm run of this branch naming only the image jobs, with the aarch64 job's limit set to 30 minutes for that run only, so that its build step is cut after a minute and the cut path is read, while x86_64 takes the normal path
- 2026-12-22T21:05Z Coordinator: waiting, nothing to do on the task itself. Its test run needs main's x86_64 cache entries, which main's run 51089909796 (attempt 2, build step since 20:06Z) should save near 23:25Z
- 2026-12-22T23:58Z Coordinator: the test of the cut path is started now, without waiting for main's x86_64 entries, since both long x86_64 builds may yet be cut tonight and this is the change that would make a next attempt keep its work. A commit on base/cut-saves that is never merged sets the image jobs' limits to 55 minutes (x86_64, about 11 minutes of build) and 30 (aarch64, 1 minute), naming [aarch64] so that nothing else runs. To read: the limit line, the step's timeout, 'Build stopped', the partial keys, the saves, and that the products job fails instead of using a half-built image
- 2026-12-23T00:32Z Coordinator: the cut path is read on both architectures in run 51203166391 (both image jobs cut on purpose):
  - aarch64: the build step's limit 1 minute, 'The action Build has timed out after 1 minutes', our elements exported and saved under own-aarch64-rouge-own-…-partial-51203166391-1, the save checked.
  - x86_64: limit 12 minutes, timed out, BuildStream found still running and stopped (the warning 'Build stopped'), 15 freedesktop-sdk artifacts exported and saved (fdsdk_cache_saved=yes); none of our 44 elements nor the kernel's 2 had finished, so nothing of theirs was saved, as intended.
  - Not seen: the products job's wait reading the build step's result (skipped in a selective run), and the path of a build that succeeds.
  - Landed on main now, with the 360-minute limit, without waiting for those two: main's second attempt (300 minutes, no fix) cannot finish before its cut at 01:05Z, since the same build on the combined run has run 308 minutes and is not done; a run on main waits for it and starts right after. If the products job's wait is wrong, that job fails and the image job's saves still happen
- 2026-12-23T00:32Z checked: Seen in a run: a build step that fails late still saves (the first real failure after this lands is read for it)
- 2026-12-23T00:32Z Coordinator: the test run's four cache entries under base/cut-saves are deleted (about 1 GB). The branch itself stays for now: its fix is on main as 146addf4 (the same change, picked onto main), and its last commit is the test-only one that is never merged
- 2026-12-23T02:57Z Coordinator: the ordinary path is read on main's run 51209027083: both image jobs succeeded with the step that gives the build what is left of the job's time, the saves ran as before, and the products job's wait took the image job's result and finished in 22.5 minutes. With the cut path tested on its branch, every item holds. The test branch base/cut-saves is kept (its test commit is not on main; deleting it is asked, not assumed)
- 2026-12-23T02:57Z done
