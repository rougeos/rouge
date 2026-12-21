---
id: T320
title: CI: ten minutes off every run of main (image job split, tamper waits, accounts O)
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T23:32Z
---

## Goal

About ten minutes off every run of main, from the weekly review (T259).

(1) The x86_64 image job heads the critical path (14 to 25 minutes warm) and composes three images one after another: product 2:29, TEST 2:58, Nvidia 2:39. Most test jobs need only the TEST image: the product and Nvidia images go to a job of their own.
(2) The tamper tests wait the whole limit for a login that must not come: 14.1 of 16.0 minutes in tamper-1, 10.1 of 12.7 in tamper-2, where a normal login comes in 17 s. They end on evidence (a second kernel start, the firmware's refusal), with the full wait kept as the fallback, and a check seen to fail first so that the test is not weakened.
(3) accounts O ends last in half the runs (21.5 to 27.9 minutes): its Flatpak part (FP 419 s, F4 83 s) or the services part (185 s) moves to another job; why F2 spends 245 s installing a tiny app is looked at.
(4) On main, a run red on a test unrelated to its change has only its failed jobs run again; checked once that the tag rule reads the second attempt.

## Done when

- [ ] The test jobs start without waiting for the product and Nvidia images, and the lab tag's rule still requires them The tamper tests end on evidence; a tampered image that does reach a login still fails them No test job of main ends more than three minutes after the others, over five runs

## Log

- 2026-12-21T13:15Z Coordinator: a limit found by the desktop's coordinator on run 50795208818 (base/kit-play): the integrity graphics job sat 38 minutes in its first download-artifact step, where the same job took 13 minutes in the run before; every other job had passed. It was cancelled and its failed jobs started again.
  - No download-artifact step in our workflows has a time limit of its own, so a stuck download holds a job until the job's limit (60 minutes).
  - The cut: timeout-minutes of about 5 on each download step, with one retry. It would have cost 5 minutes instead of 38 (60 if left alone)
- 2026-12-21T14:58Z Coordinator: a limit measured on T262's branch (run 50805086923): after merging a main that had changed bootc, the x86_64 image step took 34 minutes against 17 to 22, because the branch's cache restore matched the branch's own older entry, from before the change, and bootc was built again (20 min). The next run on the branch took 21.8 min. So a branch pays one cold build of whatever heavy element main changed, each time it merges main.
  - The cut: when a branch's own entry is older than main's newest, restore main's (or both); to measure before building
- 2026-12-21T23:32Z started
