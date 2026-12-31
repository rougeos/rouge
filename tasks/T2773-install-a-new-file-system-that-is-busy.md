---
id: T2773
title: Install: a new file system that is busy for a moment does not fail the install
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T10:07Z
---

## Goal

Installing the system can stop at its very last step with 'mount point is busy', when bootc makes the finished file system read-only and something still has a file on it open for a moment.

It was seen twice, both times while a disk for a test was made on a hosted runner: run 50458811150 (T231, 19 December) and run 52718170975 (part IG, 30 December). Both passed when run again.

The installer uses the same step of bootc. A person who meets this would see an install fail at the end, on a computer where nothing is wrong. That was never seen.

## Done when

- [ ] It is known what holds the new file system for a moment, or it is shown that it cannot be known from outside bootc
- [ ] A disk made for a test, and an install on a computer, get over a file system that is busy for a moment, and still fail with a clear word where it stays busy
- [ ] A test holds a file open for writing at that moment, and is seen red without the repair
