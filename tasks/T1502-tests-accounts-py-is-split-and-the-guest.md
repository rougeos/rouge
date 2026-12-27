---
id: T1502
title: Tests: accounts.py is split, and the guest scripts share their verdicts
status: in-progress
owner: t1500-split
area: os
created: 2026-12-24
updated: 2026-12-27T23:23Z
parent: T1389
---

## Goal

The Flatpak part with its judges goes to accounts_flatpak.py and the service parts to accounts_services.py. The Verdicts class and helpers that audio-dsp-guest.py and service-guest.py each carry go to one guest_lib.py, which new guest scripts use.

When: after S4.

## Done when

- [ ] PARTS holds the same names, and each part records the same IDs.
- [ ] A hand run of accounts.yml against an earlier base run is green.
- [ ] Verdicts is defined in one file, and every place that pushes a guest script pushes guest_lib.py with it.
- [ ] os/README.md says a new guest script uses it.

## Log

- 2026-12-27T22:08Z For this split: some guest scripts end by switching their machine off (`stick-guest.py`, `accounts-guest.py`).
  - An agent imported one on the shared build machine to use a helper in it. The order was refused only because it ran as an ordinary user.
  - So the shared library gets one check that every guest script begins with: it goes on only in a test's own virtual machine.
- 2026-12-27T23:13Z assigned: t1500-split
- 2026-12-27T23:16Z started
- 2026-12-27T23:19Z guest_lib.py committed on base/test-split: Verdicts and one helper in one file, pushed beside every script that imports it; scripts that power off, restart, partition or format refuse to run outside a test's virtual machine. Not yet run in a machine.
- 2026-12-27T23:23Z accounts.py split by the same script: accounts_lib.py, accounts_flatpak.py, accounts_services.py. Same PARTS, job arguments, wanted list and record() ids. Hand run of accounts.yml is next.
