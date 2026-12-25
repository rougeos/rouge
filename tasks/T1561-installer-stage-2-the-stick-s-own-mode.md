---
id: T1561
title: Installer, stage 2: the stick's own mode, and the service behind the screens
status: queued
owner: t1558-installer
area: os
created: 2026-12-25
updated: 2026-12-25T20:09Z
parent: T1558
---

## Goal

A USB stick that starts into an installer and nothing else, and a small service that does the work.

The screens a person sees talk to that service. They never touch a disk themselves. The service takes only a few fixed requests: look, plan, start, follow, restart.

It is the second stage of the installer's design (T1558), after the engine (T1559). It needs no answer from the owner. The screens are the fourth stage.

## Done when

- [ ] The stick starts into its own mode: no sign-in, no shell, no remote access, no update service
- [ ] A whole installation runs through the service with the network cut, driven by a test program
- [ ] Only the installer's own screens may talk to the service; every other caller is refused
- [ ] A disk that changed between the plan and the start is not touched
- [ ] If the screens die, the installation goes on and they can join it again
- [ ] A disk that held an encrypted Linux, or one of several disks that belong together, gets a clear answer and no dead end
- [ ] The mode leaves room for trying the system from the stick (D511)
- [ ] Read by both outside readers before it merges

## Log

- 2026-12-25T20:09Z From reading stage 1: a disk that held Linux with encryption or LVM is refused today, closed or not, and told to be dealt with outside the command. Many people's Linux is installed that way, so for them it is a dead end. This stage gives each disk one of three verdicts: may be erased; may be erased, with one sentence that names what is on it; not offered, with the reason.
  - First step: one page with the service's requests, its rights and what the stick's mode starts. The OS coordinator reads it before anything is built.
