---
id: T417
title: CI: x86_64 on a branch only after arm64 has passed
status: done
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T07:43Z
---

## Goal

On a branch, the x86_64 jobs of the framework's workflow run only after the arm64 tests have passed.

Found by the weekly performance review (T389): in three hours, 331 job-minutes went to x86_64 jobs of runs whose arm64 jobs had already failed the same way, and 791 to x86_64 on branches in all, a third of the workflow's runner time. x86_64 has reported without deciding a run since 2026-12-17. Each red branch run held five or six runner slots for nothing, at the hours when jobs waited 10 to 17 minutes for a runner.

On main nothing changes: both architectures always run. A branch can still ask for x86_64 at once with a word in its commit message.

The workflow file is announced to the OS coordinator before the push.

## Done when

- [x] On a branch, x86_64 starts when the arm64 tests are green, or at once when the commit asks; a red arm64 run starts no x86_64 job. Shown on two runs, one green and one made to fail.
- [x] main's runs are unchanged, read from a run; agents/ci.md and kit/docs/ci.md say the new rule.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:18Z Announced to the OS coordinator before any push, as agreed for the workflows: nothing of the base reads the framework's x86_64 branch jobs; cleared. The runner queue measured by the review is the organization's limit of 60 jobs at once; that question is in the owner's inbox as T424, raised by the OS coordinator with both sides' figures.
- 2026-12-22T04:28Z started
- 2026-12-22T04:45Z Pushed kit/t417-x86-after-arm64 eb70980a (one signed commit), after the coordinator's clearance and T416's verdict. The change:
  - kit.yml: a new job build (x86_64, after arm64) that needs the plan and every arm64 test job, and runs on a branch only when the plan has x86_64 and they all passed, with x86_64 test and image jobs of its own (same names, matrices and steps).
  - The existing build (x86_64) and its jobs are main's path, unchanged, and on a branch run only with the word x86_64-now in brackets in the head commit.
  - Separate test jobs because a job needing both builds would wait on main for the second's condition, which GitHub reads only once the arm64 tests end.
  - The plan gets an x86_64_now output.
  - kit/tests/tools/ci reads either build and says when a failed arm64 test is why x86_64 did not run.
  - agents/ci.md and kit/docs/ci.md updated.
  - Probe branch kit/t417-probe 9caa9e20 on top: every test job fails at once, on purpose, to show that no x86_64 job starts. It is for the coordinator to delete after.
- 2026-12-22T04:55Z Probe run 50974740589 on kit/t417-probe 9caa9e20, made to fail: it failed as meant.
  - The plan said x86_64 yes (the branch changes kit.yml), at once no.
  - Every arm64 test job failed on purpose: conformance, unit-pictures, behaviour-1/2/3, and the shard guard.
  - build (x86_64, after arm64) was skipped, and so was every x86_64 test and image job of both paths. Not one x86_64 runner was used.
  - The branch stays until the coordinator says.
- 2026-12-22T05:25Z Green run 50974713974 on kit/t417-x86-after-arm64, eb70980a: all green. Push at 04:44:54.
  - arm64: the build ended at 04:48:58, the five test jobs ran from 04:49:03, and the shard guard ended at 05:01:48. The arm64 verdict came 16.9 min after the push.
  - The plan said x86_64 yes, at once no. build (x86_64, after arm64) started at 05:01:42, right after the last arm64 test (behaviour-1, 05:01:38), and ended at 05:07:07.
  - The x86_64 tests ran 05:07:10 to 05:20:03. The x86_64 result came 35.2 min after the push, against about 17 when it ran beside arm64. That is the accepted cost: x86_64 decides no branch run.
  - The original x86_64 jobs and their box image were skipped, as meant on a branch.
  - Not shown on a run: the word x86_64-now (the plan's step, read in the workflow file) and main (its jobs' conditions are unchanged: main takes the original jobs, and the -after twins have a not-main condition). A run of main after landing shows it.
- 2026-12-22T05:25Z checked: On a branch, x86_64 starts when the arm64 tests are green, or at once when the commit asks; a red arm64 run starts no x86_64 job. Shown on two runs, one green and one made to fail.
- 2026-12-22T05:34Z On main (the commit after 45d7b3b5), landed on run 50974713974 read by the coordinator: the arm64 verdict in 16.9 minutes, the x86_64 build starting four seconds after the last arm64 test, the x86_64 tests ending 35.2 minutes after the push. The probe run, where every arm64 test failed on purpose, used no x86_64 runner.
  - The push was held 12 minutes so that it would not replace main's queued run on the scroll fix.
  - Still to show: a run of main after this landing with both architectures starting at once, as before.
- 2026-12-22T06:03Z Main is unchanged, read from main's run 50983935751 on 065c74cb, the first kit run of main with T417 in it. Its run on f4f27909 was cancelled while pending, replaced by the next push.
  - plan was skipped, as on main.
  - build (arm64) and build (x86_64) both started at 05:54:26 to 05:54:28.
  - The x86_64 tests started at 05:59:34, three seconds after their build ended (05:59:31), while the arm64 tests were still running (started 05:58:20). So x86_64 does not wait for arm64 on main.
  - The -after twins had not appeared yet when read. They wait on test-arm64 and are skipped on main by their condition.
- 2026-12-22T06:03Z checked: main's runs are unchanged, read from a run; agents/ci.md and kit/docs/ci.md say the new rule.
- 2026-12-22T07:43Z checked: Checked by the coordinator and on main.
- 2026-12-22T07:43Z done

## Result

On main since 2026-12-22: on a work branch, the x86_64 jobs start only after every arm64 test has passed, or at once when the commit asks with [x86_64].

Read by the coordinator: the landing run 50974713974 (arm64 verdict in 16.9 minutes, the x86_64 build starting four seconds after the last arm64 test) and main's first run with it, 50983935751, where both architectures still start at once.

A probe run in which every arm64 test failed on purpose used no x86_64 runner.
