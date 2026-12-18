---
id: T214
title: Delivery: from a published image to an installed, updating machine, for people who are not us
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T22:43Z
---

## Goal

Brick 6 of the plan (specs/os-plan.md), part of the delivery mechanism: today a machine gets our OS because we write a prepared disk to it ourselves (the lab), and a VM because a tool makes its disk. People building on top need to put an image on a machine of theirs: a documented way from a published image to an installed, updating machine (x86_64 PC first; what a Mac would need is brick 4's), and the published names an update follows (which tag is the newest good build of main, which is a release). Real signing keys are not part of this task: they need the owner and are made when a first release is near.

## Done when

- [ ] From a published image to an installed machine in written steps that someone outside the OS part followed
- [ ] The tags a machine follows for updates are written and kept by CI: newest good build, and how a release will be named
- [ ] The same for a work branch's image, for a team that needs to try a change of the image itself
