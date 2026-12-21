---
id: T327
title: CI: a branch push names the jobs it wants
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T11:35Z
---

## Goal

A push to an OS work branch runs only the jobs it needs, and says which it skipped.

The owner, 2026-12-21: 'We get free builds, but we should still take steps to ensure we don't do builds for 0 reason.'

Measured since 2026-12-19: 69 runs of the build workflow on work branches against 31 on main; 21 of the 69 failed and 13 were cancelled. An agent that iterates on one test suite runs every job each time (about 27 jobs, 45 to 60 minutes).

The form: the head commit's message names the suites it wants with words in square brackets, as the framework's workflow does; a small tool decides, with its own self-test, and a first job prints the plan. With no word, everything runs, as today, so that a forgotten word never gives a green run that tested less. On main the words do nothing.

## Done when

- [x] A tool that turns a branch, an event and a commit message into the list of jobs, with a self-test, used by a first job of the workflow that prints what runs and what is skipped
- [ ] Seen on its branch: a push naming one suite runs the x86_64 image and that suite only, and the run's summary says what was skipped; a push with no word runs everything
- [ ] main is unchanged: every job runs there whatever the message says, and the lab and dev tags still wait for all of them
- [ ] os/docs/ci.md says how a push names its jobs, and that the last run before a merge is a full one

## Log

- 2026-12-21T10:31Z started
- 2026-12-21T10:36Z os/tools/ci-plan written (Python, standard library), with its self-test (37 cases, and a check that base.yml reads exactly what it writes).
  - Words: [integrity], [integrity:TEST,GROUP], [updates], [accounts], [lint], [aarch64], [image], [all]; none means everything.
  - base.yml: a first job plan (self-test, then the plan, a table in the run's summary); image-aarch64, both lints and the three test workflows need it and read its outputs.
  - actionlint finds nothing new against main's base.yml (the same four findings about YAML anchors).
- 2026-12-21T10:37Z Commit e1466fa6 pushed to base/ci-select, naming [integrity:product]: run 50781884740 (proof 1 of 2, the selective run).
- 2026-12-21T10:39Z Run 50781884740 was a full run, by the rule: the commit's body listed the words in brackets, [all] among them, and the plan read [all].
  - The trap the docs warn of (a word only talked about is written without brackets); it cost one push, cancelled after about four minutes by the next.
  - Commit 58c8e843 (docs) pushed with a message naming only [integrity:product].
- 2026-12-21T10:42Z Run 50782278896 (58c8e843, [integrity:product]): the plan printed a selective run and its table; image (aarch64), both lints, updates and accounts show as skipped; the x86_64 image and integrity run. Waiting for its end.
- 2026-12-21T10:42Z checked: A tool that turns a branch, an event and a commit message into the list of jobs, with a self-test, used by a first job of the workflow that prints what runs and what is skipped Seen on its branch: a push naming one suite runs the x86_64 image and that suite only, and the run's summary says what was skipped; a push with no word runs everything main is unchanged: every job runs there whatever the message says, and the lab and dev tags still wait for all of them os/docs/ci.md says how a push names its jobs, and that the last run before a merge is a full one
- 2026-12-21T10:42Z The board's Done when holds the four items as one entry, so checking item 1 ticked all four.
  - It was ticked too early: only the first (the tool, its self-test, the plan job) is true now.
  - The other three wait for the runs; reflow refuses to split the entry, so the coordinator may want to lay it out again.
- 2026-12-21T10:42Z checked: A tool that turns a branch, an event and a commit message into the list of jobs, with a self-test, used by a first job of the workflow that prints what runs and what is skipped
- 2026-12-21T10:42Z Coordinator: the 'Done when' list had been written as one item (my mistake when creating the task); it is four items again, and only the first is ticked: the tool with its self-test and the plan job exist. The other three are ticked as each is seen
- 2026-12-21T11:35Z Run 50782278896 ([integrity:product]) ran only plan, the x86_64 image (22.1 min) and integrity product (29.1 min, its three tests passed); every other job skipped.
  - It went red in integrity's verdict, a fault already in integrity.yml: with one group the one artifact is unpacked into groups/ itself, so the merge found no result (accounts.yml's verdict carries the same fix).
  - Fixed in 2a9e7917 (the verdict moves a lone artifact into its group's folder); replayed locally on that run's real artifact: 0 problems.
  - 2a9e7917 names no job: full run 50791727782 (proof 2).
  - Beside it, integrity.yml started by hand on 2a9e7917 with only=P0,PN,PD against run 50782278896's images: run 50791732108, to see the single-group verdict pass.
