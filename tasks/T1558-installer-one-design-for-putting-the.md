---
id: T1558
title: Installer: one design for putting the system on a person's computer
status: in-progress
owner: t1558-installer
area: os
created: 2026-12-25
updated: 2026-12-25T17:22Z
parent: T214
---

## Goal

One design for how a person puts the system on their own computer: from the USB stick to the first sign-in.

Today only our test image can be installed, with a command. The parts of a real installer are decided or designed one by one, and each of them says "this goes with the installer": the disk's layout with room for swap (T086), whose keys the computer trusts (T246), no installation without a security chip (D188), the first account and the setup screens (T497).

This task puts them in one order, says what is missing and splits the building into stages. Nothing is built in it. The installer is the fourth of the large pieces in the order the owner chose (D167).

## Done when

- [ ] A design: the steps in order, what each one needs and what happens when it fails or the power goes
- [ ] Who does what: the OS part, the setup screens, the desktop
- [ ] The building in stages, each one that can be tested in a virtual machine named as such
- [ ] The questions that are the owner's, each with a recommendation

## Log

- 2026-12-25T17:22Z started
