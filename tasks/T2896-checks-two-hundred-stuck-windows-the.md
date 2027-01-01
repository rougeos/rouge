---
id: T2896
title: Checks: two hundred stuck windows, the limit on slower x86_64 machines
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T07:46Z
parent: T2600
---

## Goal

The check of two hundred stuck windows was red once on main, on x86_64 only, for build 84 (run 52918722308, first attempt).

It allows a stuck window's frame three times what the same windows take while they answer. That run read 5.50 ms against 1.70 ms, which is 3.2 times. The second attempt passed at its limit.

The build is not the cause as far as measured: builds 83 and 84, six pairs in turn on one hosted machine (gh-52923376297), are equal, 2.34 to 2.39 ms against 1.16, which is 2.0 times. That machine is a faster kind than the red one's may have been; the red one's kind is not known.

So the ratio depends on the machine, and three times is too near for some. Do not only raise the number: find what the marks cost there, or measure in a way that does not depend on the machine.

## Done when

- [ ] The ratio is measured on at least three kinds of hosted x86_64 machine, with builds 83 and 84, and the figures are in the log
- [ ] The check judges so that it passes on each of them with nothing wrong, and is red with a marking that is made slower on purpose
