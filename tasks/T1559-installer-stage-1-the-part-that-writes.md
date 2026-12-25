---
id: T1559
title: Installer, stage 1: the part that writes the disk
status: queued
owner: t1558-installer
area: os
created: 2026-12-25
updated: 2026-12-25T17:30Z
parent: T1558
---

## Goal

The installer's engine, the part that writes the disk, is safe to use for people who are not us.

Today it is a command in the test image. It checks the disk well, but an installation that is cut in the middle is not recognized, and some refusals show the words of another tool.

It is the first stage of the installer's design (T1558). It waits for nobody.

## Done when

- [ ] A disk whose installation was cut is recognized as unfinished, and a new run starts it again
- [ ] Before the one point where the person agrees, nothing on any disk has changed: a test compares the disks
- [ ] The power is cut at each step in a test: the old disk is whole before that point, and unfinished or done after it
- [ ] A computer without a working security chip is refused before anything is written
- [ ] An installation without a network starts with Secure Boot on, and the updater finds nothing to fetch
- [ ] Every refusal is one plain sentence
