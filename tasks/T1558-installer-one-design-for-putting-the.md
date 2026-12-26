---
id: T1558
title: Installer: one design for putting the system on a person's computer
status: done
owner: t1558-installer
area: os
created: 2026-12-25
updated: 2026-12-26T11:54Z
parent: T214
---

## Goal

One design for how a person puts the system on their own computer: from the USB stick to the first sign-in.

Today only our test image can be installed, with a command. The parts of a real installer are decided or designed one by one, and each of them says "this goes with the installer": the disk's layout with room for swap (T086), whose keys the computer trusts (T246), no installation without a security chip (D188), the first account and the setup screens (T497).

This task puts them in one order, says what is missing and splits the building into stages. Nothing is built in it. The installer is the fourth of the large pieces in the order the owner chose (D167).

## Choice

May the first installer work like this?

It is a USB stick that needs no network. It erases one whole disk, installs the system and restarts; the account is made after that. Four points of it are yours.

Protection at start-up (Secure Boot): to have it, a person must usually clear keys in the computer's own settings first, which is the hardest step. The installer explains it and offers to open those settings. Someone who cannot or does not want to may go on without it, after one more confirmation.

A computer with Windows or files on it: the first version erases the one disk that is chosen, after naming what is on it, and never writes to another. Installing beside Windows comes later, if people ask for it. Until then, someone with a single disk who wants to keep Windows cannot use us.

Computers with an Nvidia card: one stick holds both systems and picks the right one. The download is larger for everyone; how much is not measured yet. The other way is two downloads, and then people must know which card they have.

The smallest disk: 64 GB. A smaller one leaves too little room for two versions of the system, the apps and a person's files. This promise cannot be lowered later for a computer already installed.

The building starts with the parts that none of this changes.

1. Yes to all four (Recommended)
2. Yes, but start-up protection is required: no installing without it
3. Yes, but installing beside Windows is in the first version
4. I answer point by point

Lean: 1

## Answer

- 2026-12-26T11:44Z wrote: 1. Yes. We're going to make sure to hold the user's hand for this. Even for advanced users it's super annoying to do. 2. Ok, but I think we'll quickly need to support partitioning. Especially on mac where people will pretty much need to install side by side. 3. We'll ship a tool to make the USB stick. That tool can download the correct version based on asking the user, or even through detection on the machine. As much as possible, let's try not to require downloading both images. Though if the nvidia image is a pure layer on top of the standard image, there might be a way to make it so that it doesn't take much more space. In which case let's do that instead. 4. Yes. Even 128GB wouldn't be shocking at first until we get more requests.

## Done when

- [x] A design: the steps in order, what each one needs and what happens when it fails or the power goes
- [x] Who does what: the OS part, the setup screens, the desktop
- [x] The building in stages, each one that can be tested in a virtual machine named as such
- [x] The questions that are the owner's, each with a recommendation

## Log

- 2026-12-25T17:22Z started
- 2026-12-25T17:24Z Read the specs, decisions, the four waiting designs, the test installer and its tests. Trying in a VM: can the installer enrol keys from its own running system.
- 2026-12-25T17:28Z Tried in a VM: from the running TEST image in setup mode, keys can be written and the image then starts with Secure Boot on. A power cut before the last key left setup mode, and enrolling again worked. Existing keys files must be made writable first.
- 2026-12-25T17:28Z Writing the design and the owner's questions.
- 2026-12-25T17:29Z Design and 4 questions written for the coordinator to read: steps and power cuts, disk layout, engine and screens, keys, stick contents, six stages with their VM tests. Nothing built.
- 2026-12-25T17:30Z The design is read and accepted by the OS coordinator, with two changes.
  - The stick keeps room for trying the system without installing it, as the owner decided (D511). It comes after the first installer.
  - The program is split into an engine and a service only when the service is built (stage 2), not before.
  - Stages 1 and 2 wait for nobody. Stage 1 starts now.
- 2026-12-25T17:30Z asked: May the first installer work like this? It is a USB stick that needs no network. It erases one whole disk, installs the system and restarts; the account is made after that. Four points of it are yours. Protection at start-up (Secure Boot): to have it, a person must usually clear keys in the computer's own settings first, which is the hardest step. The installer explains it and offers to open those settings. Someone who cannot or does not want to may go on without it, after one more confirmation. A computer with Windows or files on it: the first version erases the one disk that is chosen, after naming what is on it, and never writes to another. Installing beside Windows comes later, if people ask for it. Until then, someone with a single disk who wants to keep Windows cannot use us. Computers with an Nvidia card: one stick holds both systems and picks the right one. The download is larger for everyone; how much is not measured yet. The other way is two downloads, and then people must know which card they have. The smallest disk: 64 GB. A smaller one leaves too little room for two versions of the system, the apps and a person's files. This promise cannot be lowered later for a computer already installed. The building starts with the parts that none of this changes. (1: Yes to all four (Recommended); 2: Yes, but start-up protection is required: no installing without it; 3: Yes, but installing beside Windows is in the first version; 4: I answer point by point)
- 2026-12-25T17:31Z checked: A design: the steps in order, what each one needs and what happens when it fails or the power goes
- 2026-12-25T17:31Z checked: Who does what: the OS part, the setup screens, the desktop
- 2026-12-25T17:31Z checked: The building in stages, each one that can be tested in a virtual machine named as such
- 2026-12-25T17:31Z checked: The questions that are the owner's, each with a recommendation
- 2026-12-26T11:44Z answered: 1. Yes. We're going to make sure to hold the user's hand for this. Even for advanced users it's super annoying to do. 2. Ok, but I think we'll quickly need to support partitioning. Especially on mac where people will pretty much need to install side by side. 3. We'll ship a tool to make the USB stick. That tool can download the correct version based on asking the user, or even through detection on the machine. As much as possible, let's try not to require downloading both images. Though if the nvidia image is a pure layer on top of the standard image, there might be a way to make it so that it doesn't take much more space. In which case let's do that instead. 4. Yes. Even 128GB wouldn't be shocking at first until we get more requests.
- 2026-12-26T11:53Z The owner answered the four points; they are decided as D428.
  - Protection at start-up may be left out, and the installer leads the person through it step by step.
  - The first version erases one disk. Installing beside another system comes soon after it (T1619).
  - One stick holds both versions. Measured on today's build: the Nvidia version has 84 of its 94 pieces in common with the standard one and adds about 165 MB to a download of 1.1 GB. That is the owner's own condition for one stick.
  - The smallest disk is 64 GB, or 128 if tests show 64 to be tight.
  - The tool that makes the stick (T745) is now part of the way to the installer.
- 2026-12-26T11:54Z done

## Result

The installer is designed and its four open points are decided (D428). It is built in T1559 and T1561, then the screens; installing beside another system is T1619.
