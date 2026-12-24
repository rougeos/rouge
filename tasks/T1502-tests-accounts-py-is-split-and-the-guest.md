---
id: T1502
title: Tests: accounts.py is split, and the guest scripts share their verdicts
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T20:27Z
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
