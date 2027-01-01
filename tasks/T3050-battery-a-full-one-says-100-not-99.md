---
id: T3050
title: Battery: a full one says 100%, not 99%
status: done
owner: T3046 agent
area: kit
created: 2027-01-01
updated: 2027-01-01T19:52Z
parent: T2223
---

## Goal

On the M1 Air a battery that is full shows 99% beside Fully Charged. The power service computes 99.06% from the energy and says full at the same time; the desktop passes both on.

Where the service says that the battery is full and it is within a few percent of it, the desktop says 100%. A battery held at a lower charge on purpose keeps its own number.

## Done when

- [x] A full battery at 99.06% is 100% in the menu bar, the control center, the lock screen and Settings
- [x] A battery that says full at 80% keeps 80%

## Log

- 2027-01-01T12:14Z assigned: T3046 agent
- 2027-01-01T12:14Z T3049 (Apps) was the same and is closed. Goes with T3046's agent, as its own commit, for desktop 92: full and 95% or more is told as 100%; a battery held lower keeps its number.
- 2027-01-01T13:39Z Done on branch kit/t3046-at-rest (commit 62b616ba58): a battery that says full at 95 or more is told as 100, with unit tests (99.06 full, 80 full, 99.06 discharging). For review and landing by the coordinator.
- 2027-01-01T14:05Z Read by the coordinator and joined into desktop 92 (f2c1c47141). Left: seen on the M1 Air
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760). Left: seen once on image 42
- 2027-01-01T19:06Z Image 42 runs on the M1 Air. The Mac coordinator measures this there, right after the apps' own checks
- 2027-01-01T19:52Z checked: A full battery at 99.06% is 100% in the menu bar, the control center, the lock screen and Settings
- 2027-01-01T19:52Z checked: A battery that says full at 80% keeps 80%
- 2027-01-01T19:52Z done

## Result

A full battery says 100%. Seen on the M1 Air with image 42: the battery said full at 98.96%, and the battery's menu showed 100%, Fully Charged. The menu bar, the control center, the lock screen and Settings read the same number, which is set in one place; a battery that is held at 80% keeps its 80% (unit tests).
