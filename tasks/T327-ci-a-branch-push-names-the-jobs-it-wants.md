---
id: T327
title: CI: a branch push names the jobs it wants
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T10:31Z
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
