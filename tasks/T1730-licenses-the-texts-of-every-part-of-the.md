---
id: T1730
title: Licenses: the texts of every part of the base are in the image
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T18:05Z
parent: T1595
---

## Goal

Every part of the base has its license texts in the image, in one place, so that the list of notices (T1595) can be checked against it.

Read on the test PC's image on 2026-12-26: /usr/share/licenses holds 383 folders of the project we build on, and folders for most of our own parts, each with the texts of the Rust crates in it.

Some parts of ours are not there. Seen so far: the kernel and the account service, with its crates. The others are found by comparing the elements with the folders.

## Done when

- [ ] Each element of ours that installs something has its texts under /usr/share/licenses, or a word on why it needs none
- [ ] A check of the build fails when a new element brings none
- [ ] The lines of the base are in the list of T1595

## Log

- 2026-12-26T17:55Z started
- 2026-12-26T17:56Z Branch base/licenses. Read every element: cargo services have their texts; accounts, both kernels, nvidia's modules and the Node apps need a look.
- 2026-12-26T18:05Z Edits made: accounts, bootc, anvil, btvirt and two new kernel-licenses elements; own-elements check now refuses an element with no license text and no word why. Checking cache keys and building.
