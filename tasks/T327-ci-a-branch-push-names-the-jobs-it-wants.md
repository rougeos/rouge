---
id: T327
title: CI: a branch push names the jobs it wants
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T10:37Z
---

## Goal

A push to an OS work branch runs only the jobs it needs, and says which it skipped.

The owner, 2026-12-21: 'We get free builds, but we should still take steps to ensure we don't do builds for 0 reason.'

Measured since 2026-12-19: 69 runs of the build workflow on work branches against 31 on main; 21 of the 69 failed and 13 were cancelled. An agent that iterates on one test suite runs every job each time (about 27 jobs, 45 to 60 minutes).

The form: the head commit's message names the suites it wants with words in square brackets, as the framework's workflow does; a small tool decides, with its own self-test, and a first job prints the plan. With no word, everything runs, as today, so that a forgotten word never gives a green run that tested less. On main the words do nothing.

## Done when

- [ ] A tool that turns a branch, an event and a commit message into the list of jobs, with a self-test, used by a first job of the workflow that prints what runs and what is skipped Seen on its branch: a push naming one suite runs the x86_64 image and that suite only, and the run's summary says what was skipped; a push with no word runs everything main is unchanged: every job runs there whatever the message says, and the lab and dev tags still wait for all of them os/docs/ci.md says how a push names its jobs, and that the last run before a merge is a full one

## Log

- 2026-12-21T10:31Z started
- 2026-12-21T10:36Z os/tools/ci-plan written (Python, standard library), with its self-test (37 cases, and a check that base.yml reads exactly what it writes).
  - Words: [integrity], [integrity:TEST,GROUP], [updates], [accounts], [lint], [aarch64], [image], [all]; none means everything.
  - base.yml: a first job plan (self-test, then the plan, a table in the run's summary); image-aarch64, both lints and the three test workflows need it and read its outputs.
  - actionlint finds nothing new against main's base.yml (the same four findings about YAML anchors).
- 2026-12-21T10:37Z Commit e1466fa6 pushed to base/ci-select, naming [integrity:product]: run 50781884740 (proof 1 of 2, the selective run).
