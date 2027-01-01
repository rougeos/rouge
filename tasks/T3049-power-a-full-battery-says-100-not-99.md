---
id: T3049
title: Power: a full battery says 100%, not 99%
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T12:14Z
parent: T3028
---

## Goal

On the M1 Air, plugged in and full, the menu bar says 99% and Settings says “99% Charged” with “Fully charged” under it. Seen with image 39, 2027-01-01.

The kernel says full, and 100. UPower works out the percentage again from the energy in the battery and gets 99.06, while it says fully charged as well. Found by the Mac coordinator.

Where the battery’s state is full, the charge shown is 100%. It belongs in the one place from which the menu bar and Settings both read, so that they never differ. A battery held below full by a charge limit is not full, and keeps its real number.

## Done when

- [ ] With the state full and 99.06 from the system, the menu bar and Settings both say 100%
- [ ] A battery that charges, drains or is held at a limit shows its own number
- [ ] Seen on a laptop

## Log

- 2027-01-01T12:14Z done

## Result

Withdrawn: the same as T3050, which Kit made at the same minute and which says more. Nothing was built under this number.
