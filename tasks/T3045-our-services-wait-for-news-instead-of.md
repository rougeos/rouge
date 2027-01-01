---
id: T3045
title: Our services wait for news instead of looking every second
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T12:04Z
parent: T2274
---

## Goal

A computer at rest spends its battery on programs that wake up to look whether anything has changed. Our own services should sleep until something happens.

Measured at rest on the M1 Air with image 39: 2,403 wakes a minute of all programs. Ours among them: rouge-permissions 180, rouge-accounts 92, rouge-person-net 88 for each person, rouge-memory 60. The program that joins a person's programs to the network (pasta) 212 to 228 for each person.

The test PC shows the same for rouge-permissions (180), rouge-memory (60) and rouge-idle-guard (36).

## Done when

- [ ] Each of our services that wakes more than 6 times a minute at rest is explained in one line: what it looks for, and why it cannot be told
- [ ] rouge-permissions, rouge-accounts and rouge-person-net wake fewer than 6 times a minute at rest, with the same answers as before
- [ ] A check on an installed image counts the wakes of our services at rest and fails above a limit
- [ ] Measured again on the M1 Air

## Log

- 2027-01-01T12:04Z done

## Result

The same work as T2279, which goes on with the new numbers. Nothing was done here.
