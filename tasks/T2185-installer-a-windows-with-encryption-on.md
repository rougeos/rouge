---
id: T2185
title: Installer: a Windows with encryption on another disk is not locked out
status: queued
owner: t1876-into
area: os
created: 2026-12-27
updated: 2026-12-27T20:07Z
parent: T1558
---

## Goal

Someone installs the system on one disk of a computer that also has Windows on another disk. Windows must still open afterwards without a surprise.

Windows encrypts its disk by default on new PCs, and the key hangs on the computer's start-up protection. Our installation changes that protection, so Windows then asks for a 48-digit recovery key. A person who does not have it at hand has lost their files.

Today's installer says nothing about it, and on one path it advises to clear the security chip, which would lock such a Windows for certain.

Found while designing the installation beside Windows (T1619, `build/t1619/design.md`, sections 1 and 8). It does not wait for that design's answers: it concerns the installer we have.

## Done when

- [ ] The stick finds an encrypted Windows volume on any disk of the computer, and does not change the start-up keys while its protection is active: it says what to do in Windows first and stops with nothing written
- [ ] The advice to clear the security chip is never given while such a volume is in the computer
- [ ] The page for people says it before the firmware's keys are cleared, because our stick starts only after that
- [ ] A test with made-up volumes: active, paused, without a key, damaged, and none
