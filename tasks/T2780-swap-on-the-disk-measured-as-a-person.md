---
id: T2780
title: Swap on the disk: measured as a person uses a computer, and swap files as on macOS
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T11:11Z
parent: T086
---

## Goal

Swap on the disk was measured in one case only: a single program that fills the memory with random data as fast as it can. That is the worst case, and in it the disk gave no more room before the biggest app is paused.

A person's day is another case: many apps open, most of them idle. The owner points to laptops with 8 GB that stay usable because they swap to a fast disk. This was never measured here.

Owner, 2026-12-30: "I don't understand how disk swap doesn't give more advantages with the speed of SSDs these days."

## Done when

- [ ] Measured on a real SSD with 8 GB of memory, or memory held to 8 GB: many apps open and most of them idle, how many stay open, and how long going back to one takes, with compressed memory only and with swap on the disk behind it
- [ ] The same with what is unused written to the disk while the computer has time, not only when memory is full
- [ ] It is written down what swap files on the main partition would take, encrypted by the swap code itself as macOS does it: the size of the change to Linux, what the file system asks for, and how it grows
- [ ] The owner has the figures and a recommendation: a partition, files, or both
