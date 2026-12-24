---
id: T1186
title: Support /sys/class/platform-profile in power-profiles-daemon for Apple Silicon (apple-clpc)
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T02:42Z
blocked: The project's class support leaves a two-mode device alone: the coordinator decides the way on
---

## Goal

Enable power-profiles-daemon (rouge/power-modes.bst) to drive the non-ACPI Linux /sys/class/platform-profile class interface exposed by our 7.4.0-rouge-apple kernel's apple-clpc driver on Apple Silicon Macs.

On bare-metal M1 (7.4.0-rouge-apple), /sys/class/platform-profile/platform-profile-0 is already live (name = apple-clpc, choices = low-power balanced, profile = balanced), while /sys/firmware/acpi does not exist on DeviceTree arm64.

Unblocks native power-saver / balanced modes in the battery menu on Apple Silicon and closes the power-profiles cell of the M1 hardware support matrix (T597).

## Done when

- [ ] rouge/power-modes.bst includes upstream /sys/class/platform-profile class support (post-0.30 main commit or vendored patch)
- [ ] power-profiles-daemon.service ConditionPathExistsGlob and ReadWritePaths cover /sys/class/platform-profile without widening /sys access unnecessarily
- [ ] G15 tests /sys/class/platform-profile and bare-metal M1 exposes power-saver and balanced via org.freedesktop.UPower.PowerProfiles

## Log

- 2026-12-24T02:36Z Accepted, and it starts now: it completes a brick that is on main (T899) for the Macs.
  - How: the element pins a commit of the project after 0.30, not a patch of ours. The project is GPL, and this repository holds no GPL file.
  - Every change between 0.30 and that commit is read, because the program runs with privilege.
- 2026-12-24T02:36Z started
- 2026-12-24T02:42Z Read every commit from 0.30 to the project's main (23). Oldest with complete class support and its hotplug fix: 1fded7c.
  - Built 0.30, 1fded7c and main and tried them over fake trees. A class device that offers only low-power and balanced gives no modes in any of them: the project wants balanced and performance.
  - With the class support, a PC with ACPI modes is driven through the class devices too, so our unit must open them or setting a mode there fails (read in the code, not tried).
  - Nothing changed in the repository. Waiting for the coordinator's decision.
- 2026-12-24T02:42Z blocked: The project's class support leaves a two-mode device alone: the coordinator decides the way on
