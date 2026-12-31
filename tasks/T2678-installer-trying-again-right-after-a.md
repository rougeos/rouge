---
id: T2678
title: Installer: trying again right after a stopped installation
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T01:06Z
---

## Goal

When the installer's service is ended in the middle of an installation and the person tries again at once, the same disk is refused for some seconds: the old installation is still finishing its last write. The refusal is right, but it reads as if the disk could not be used.

## Done when

- [ ] A second try right after a stopped installation waits for the old one to let go of the disk, or says that it is still finishing
