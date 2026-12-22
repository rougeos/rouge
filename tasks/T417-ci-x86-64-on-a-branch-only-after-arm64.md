---
id: T417
title: CI: x86_64 on a branch only after arm64 has passed
status: queued
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:16Z
---

## Goal

On a branch, the x86_64 jobs of the framework's workflow run only after the arm64 tests have passed.

Found by the weekly performance review (T389): in three hours, 331 job-minutes went to x86_64 jobs of runs whose arm64 jobs had already failed the same way, and 791 to x86_64 on branches in all, a third of the workflow's runner time. x86_64 has reported without deciding a run since 2026-12-17. Each red branch run held five or six runner slots for nothing, at the hours when jobs waited 10 to 17 minutes for a runner.

On main nothing changes: both architectures always run. A branch can still ask for x86_64 at once with a word in its commit message.

The workflow file is announced to the OS coordinator before the push.

## Done when

- [ ] On a branch, x86_64 starts when the arm64 tests are green, or at once when the commit asks; a red arm64 run starts no x86_64 job. Shown on two runs, one green and one made to fail.
- [ ] main's runs are unchanged, read from a run; agents/ci.md and kit/docs/ci.md say the new rule.
- [ ] Checked by the coordinator and on main.
