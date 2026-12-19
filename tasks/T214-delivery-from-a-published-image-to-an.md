---
id: T214
title: Delivery: from a published image to an installed, updating machine, for people who are not us
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-19T09:15Z
---

## Goal

Brick 6 of the plan (specs/os-plan.md), part of the delivery mechanism: today a machine gets our OS because we write a prepared disk to it ourselves (the lab), and a VM because a tool makes its disk. People building on top need to put an image on a machine of theirs: a documented way from a published image to an installed, updating machine (x86_64 PC first; what a Mac would need is brick 4's), and the published names an update follows (which tag is the newest good build of main, which is a release). Real signing keys are not part of this task: they need the owner and are made when a first release is near.

## Done when

- [ ] From a published image to an installed machine in written steps that someone outside the OS part followed
- [ ] The tags a machine follows for updates are written and kept by CI: newest good build, and how a release will be named
- [ ] The same for a work branch's image, for a team that needs to try a change of the image itself

## Log

- 2026-12-19T09:15Z started
- 2026-12-19T09:15Z Coordinator: started as brick 6, now that brick 4's first answer is in and bricks 3 and 5 are in other hands. Stage one is a proposal with trials, nothing merged, as for the services and variants bricks: the ways from a published image to an installed machine measured against each other, the tags a machine follows, and what is the owner's to decide. I choose the form from it before anything is built
- 2026-12-19T09:15Z started
