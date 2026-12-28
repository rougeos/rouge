---
id: T1502
title: Tests: accounts.py is split, and the guest scripts share their verdicts
status: done
owner: t1500-split
area: os
created: 2026-12-24
updated: 2026-12-28T06:04Z
parent: T1389
---

## Goal

The Flatpak part with its judges goes to accounts_flatpak.py and the service parts to accounts_services.py. The Verdicts class and helpers that audio-dsp-guest.py and service-guest.py each carry go to one guest_lib.py, which new guest scripts use.

When: after S4.

## Done when

- [x] PARTS holds the same names, and each part records the same IDs.
- [x] A hand run of accounts.yml against an earlier base run is green.
- [x] Verdicts is defined in one file, and every place that pushes a guest script pushes guest_lib.py with it.
- [x] os/README.md says a new guest script uses it.

## Log

- 2026-12-27T22:08Z For this split: some guest scripts end by switching their machine off (`stick-guest.py`, `accounts-guest.py`).
  - An agent imported one on the shared build machine to use a helper in it. The order was refused only because it ran as an ordinary user.
  - So the shared library gets one check that every guest script begins with: it goes on only in a test's own virtual machine.
- 2026-12-27T23:13Z assigned: t1500-split
- 2026-12-27T23:16Z started
- 2026-12-27T23:19Z guest_lib.py committed on base/test-split: Verdicts and one helper in one file, pushed beside every script that imports it; scripts that power off, restart, partition or format refuse to run outside a test's virtual machine. Not yet run in a machine.
- 2026-12-27T23:23Z accounts.py split by the same script: accounts_lib.py, accounts_flatpak.py, accounts_services.py. Same PARTS, job arguments, wanted list and record() ids. Hand run of accounts.yml is next.
- 2026-12-28T00:15Z The stick's script with its guard passed updates part IS (I9) on base/test-split, run 52191404671, on the images of run 52185682085.
- 2026-12-28T01:25Z Hand run of accounts.yml in short mode on base/test-split, run 52198740326, against run 52185682085: 229 results each, same IDs in the same order in each job, same results, titles and criteria; all passed or recorded as there. No guard refusal.
- 2026-12-28T01:25Z Full mode, run 52191402074: six of twelve jobs passed, six were ended at the job's 75 minutes while their counts were still rising; no failure, refusal or traceback in their logs. The limit, not the split, is what to look at.
- 2026-12-28T01:28Z Read by the coordinator: `guest_lib.py` and the guard (a6d4878e8), and the comparisons. Accepted.
  - The guard refuses unless the machine is virtual and runs the TEST image.
  - The script runs last on the sixteenth joint branch, so that no branch in flight is broken.
  - The accounts test at full counts did not end in 75 minutes a job; that is a task of its own.
- 2026-12-28T03:08Z blocked: The script that splits the files is read and accepted. It runs last on the sixteenth joint branch, once everything else is in it, so that no branch in work is broken by it.
- 2026-12-28T04:07Z Merged into the sixteenth joint branch (6dd1f0161). Every definition compared after the split: the same. Full run 52221675647.
- 2026-12-28T06:04Z checked: PARTS holds the same names, and each part records the same IDs.
- 2026-12-28T06:04Z checked: A hand run of accounts.yml against an earlier base run is green.
- 2026-12-28T06:04Z checked: Verdicts is defined in one file, and every place that pushes a guest script pushes guest_lib.py with it.
- 2026-12-28T06:04Z checked: os/README.md says a new guest script uses it.
- 2026-12-28T06:04Z done

## Result

On main with the sixteenth joint branch. The account tests are split by subject, and guest scripts share one file for their verdicts.
