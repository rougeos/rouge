---
id: T2484
title: The locked screen's program takes 328 MB with software drawing
status: in-progress
owner: t2330-app-icon
area: kit
created: 2026-12-28
updated: 2026-12-28T22:01Z
---

## Goal

On the image of 2026-12-28, in a virtual machine without a graphics card, the program that draws the locked screen and the sign-in screen takes 328 MB. The compositor beside it takes 59 MB.

It runs the whole time that a person is signed in, and once more for each person who is. On a computer with little memory that is room which their apps do not have.

## Done when

- [ ] It is known what the memory goes to, measured part by part, with software drawing and with a graphics card
- [ ] What costs memory and gives nothing is gone, with the number before and after
- [ ] A limit is in the check, so that it does not grow again unseen

## Log

- 2026-12-28T22:00Z started
- 2026-12-28T22:01Z kit/tests/bench/lock_memory.py written (kit/t2484-lock-memory 9f37adc8fb): the lock program at rest under our compositor by part, beside the desktop's program, an empty one and Node; first run gh-52394844393 (hosted x86_64, software drawing). T2483 is on kit/joint-67.
