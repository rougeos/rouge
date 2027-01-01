---
id: T3050
title: Battery: a full one says 100%, not 99%
status: queued
owner: T3046 agent
area: kit
created: 2027-01-01
updated: 2027-01-01T12:14Z
parent: T2223
---

## Goal

On the M1 Air a battery that is full shows 99% beside Fully Charged. The power service computes 99.06% from the energy and says full at the same time; the desktop passes both on.

Where the service says that the battery is full and it is within a few percent of it, the desktop says 100%. A battery held at a lower charge on purpose keeps its own number.

## Done when

- [ ] A full battery at 99.06% is 100% in the menu bar, the control center, the lock screen and Settings
- [ ] A battery that says full at 80% keeps 80%

## Log

- 2027-01-01T12:14Z assigned: T3046 agent
- 2027-01-01T12:14Z T3049 (Apps) was the same and is closed. Goes with T3046's agent, as its own commit, for desktop 92: full and 95% or more is told as 100%; a battery held lower keeps its number.
