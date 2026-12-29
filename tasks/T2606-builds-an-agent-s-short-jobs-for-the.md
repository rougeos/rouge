---
id: T2606
title: Builds: an agent's short jobs for the base run on hosted runners instead of the owner's Mac
status: done
owner: hosted-jobs
area: os
created: 2026-12-29
updated: 2026-12-29T13:13Z
---

## Goal

Tests of our services, small builds and small virtual machines wait in one line on the owner's Mac, because its memory allows only one heavy job at a time.

Measured on 2026-12-29: one job ran and five waited, the longest for 36 minutes. A second place in the line was tried, and the Mac was short of memory within a minute.

The desktop has a way for this already: one command runs an agent's own job on a hosted runner. The base gets the same, on both processors.

Decided by the lead coordinator, 2026-12-29: a workflow of the base's own, on work branches only, that can read the repository and nothing else, holds no secret, and writes nothing to the shared cache.

## Done when

- [x] One command starts a job on a hosted runner, waits for it, shows its output and stops it, for Intel and ARM
- [x] It refuses `main`, a home folder's path, a key or a token in the command, and cannot reach a secret or write the cache; each refusal is tested
- [x] The tests of one of our services run there, and a small virtual machine starts there; the time from the command to the result is told for both
- [x] The rules for agents say which job goes where

## Log

- 2026-12-29T11:58Z started
- 2026-12-29T11:58Z Workflow os-job.yml and tool os/tools/hosted written, sharing kit's tool; refusals and workflow rules tested, each seen failing once. No hosted run yet: the workflow must land on main first.
- 2026-12-29T12:23Z Proven on hosted runners: a service's tests pass on both processors (answer in under 2 minutes), a test image starts in a virtual machine on x86_64 (about 6 minutes), stop works, main is refused. ARM runners have no /dev/kvm.
- 2026-12-29T12:24Z checked: One command starts a job on a hosted runner, waits for it, shows its output and stops it, for Intel and ARM
- 2026-12-29T12:24Z checked: It refuses `main`, a home folder's path, a key or a token in the command, and cannot reach a secret or write the cache; each refusal is tested
- 2026-12-29T12:24Z checked: The tests of one of our services run there, and a small virtual machine starts there; the time from the command to the result is told for both
- 2026-12-29T12:24Z checked: The rules for agents say which job goes where
- 2026-12-29T12:24Z It works, and agents use it. A service's tests gave their result 105 seconds after the command was typed, for both processors; a small virtual machine with a test image took under 6 minutes. The Mac's line is no longer in the way of either.
  - ARM runners cannot run virtual machines this way; Intel ones can.
- 2026-12-29T12:24Z done
- 2026-12-29T13:13Z The base's hosted runner is Ubuntu 24.04, whose OpenSSL lacks what the account service's tests of sealed records need (the root tests use 26.04 for that), so those fail there.
