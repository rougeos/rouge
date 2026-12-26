---
id: T1186
title: Support /sys/class/platform-profile in power-profiles-daemon for Apple Silicon (apple-clpc)
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-26T21:42Z
---

## Goal

Enable power-profiles-daemon (rouge/power-modes.bst) to drive the non-ACPI Linux /sys/class/platform-profile class interface exposed by our 7.4.0-rouge-apple kernel's apple-clpc driver on Apple Silicon Macs.

On bare-metal M1 (7.4.0-rouge-apple), /sys/class/platform-profile/platform-profile-0 is already live (name = apple-clpc, choices = low-power balanced, profile = balanced), while /sys/firmware/acpi does not exist on DeviceTree arm64.

Unblocks native power-saver / balanced modes in the battery menu on Apple Silicon and closes the power-profiles cell of the M1 hardware support matrix (T597).

## Choice

May we keep a small fork of the program behind the power modes?

The program is power-profiles-daemon. Two changes of a few lines each are waiting for this, and both have been tried on real computers.

**A low-power mode on a MacBook Air.** The program only takes a computer that has a third, faster mode. The MacBook Air has two, because it has no fan.

**Smoother scrolling on PCs** (T1575). Between two frames the processor slows down, so the next frame takes longer. Leaning a little more to speed while plugged in makes an app's slowest frames much shorter, and at rest the computer draws what it draws today.

The program's license is the GPL, and you decided that this repository holds no GPL files. So the changes cannot lie here as patches.

I recommend the fork. You chose the same for the Mac's kernel. It needs your yes because it is a new public repository in the organization.

Without it, the PC change is still possible as a second program of ours beside the first. That one is built, but it is far larger, runs as root, and the two can overwrite each other.

1. A small fork of our own, with these two changes
2. The same, and we also propose both changes to the project now, in public
3. No fork: the MacBook Air has no power modes for now, and PCs get our second program

Lean: 1

## Answer

- 2026-12-26T11:50Z wrote: What program is this? Does it really make sense to use that program as base or should we do a rewrite inspired by it (clean room) like we did for sound?

## Done when

- [x] rouge/power-modes.bst includes upstream /sys/class/platform-profile class support (post-0.30 main commit or vendored patch)
- [x] power-profiles-daemon.service ConditionPathExistsGlob and ReadWritePaths cover /sys/class/platform-profile without widening /sys access unnecessarily
- [x] G15 tests /sys/class/platform-profile and bare-metal M1 exposes power-saver and balanced via org.freedesktop.UPower.PowerProfiles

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
- 2026-12-24T02:44Z Read by the coordinator and checked in the project's source: right. It rests until the Mac side has answered three questions.
  - Has the hardware a third, faster state that is worth a mode? Is there a switch for the processor's boost? And what does the low-power state save and cost, measured?
  - If there are only two honest modes, the repair belongs in the project, and telling them is the owner's call.
- 2026-12-24T02:45Z Measured apple-clpc low-power vs balanced and cpufreq boost on bare-metal M1 (7.4.0-rouge-apple, macsmc_hwmon Total System Power, settled 5 s idle + 6 s single P-core load):
  - Hardware modes: drivers/soc/apple/clpc.c exposes performance only on high_power (fan-equipped MacBook Pro) chassis; fanless M1 Air honestly exposes only low-power and balanced.
  - /sys/devices/system/cpu/cpufreq/boost exists (default 1, scaling_driver=apple-cpufreq), but boost=0 alone only trims policy4 from 3204 to 2988 MHz (-6.7% speed, 8.22 W -> 7.61 W).
  - balanced + boost=1: idle 3.81 W, 1 busy P-core 8.22 W (+4.41 W), 3204 MHz, 1,184,374 hashes/s.
  - low-power + boost=1: idle 3.81 W, 1 busy P-core 5.36 W (+1.55 W, -2.86 W / -65% active CPU delta), 1956 MHz, 719,741 hashes/s (-39.2% speed).
  - Sent measurements to os-coordinator: low-power is genuinely worthwhile, and the clean fix is upstream power-profiles-daemon allowing two-mode (low-power + balanced) platform profiles without requiring performance.
- 2026-12-24T02:45Z unblocked
- 2026-12-24T02:45Z Measured by the Mac side on the M1: with one busy core, low power draws 5.4 W for the whole laptop instead of 8.2 W, and the core is 39% slower. At rest both draw 3.8 W.
  - The hardware has no faster third state on a laptop without a fan. The switch for the boost alone saves 0.6 W, so it is no replacement.
- 2026-12-24T02:46Z asked: How do we get a low-power mode in the battery menu of a MacBook Air? The laptop has two real modes, balanced and low power. The program behind the menu, power-profiles-daemon, only takes a computer that has a third, faster one. The MacBook Air has none, because it has no fan. **What low power does there, measured on the M1:** with one processor core busy the whole laptop draws 5.4 watts instead of 8.2, and that core is 39% slower. At rest nothing changes. The change to the program is a few lines. But its license is the GPL, and you decided that this repository holds no GPL files, so the change cannot lie here as a patch. I recommend the small fork. It is what you chose for the Mac's kernel, and the change goes on the list for other projects that you asked us to keep. It needs your yes because it is a new public repository in the organization. (1: A small fork of our own, with this one change (Recommended); 2: The same, and we also propose the change to the project now, in public; 3: Wait: no power modes on these laptops until the project changes it by itself)
- 2026-12-24T02:46Z Coordinator: the Mac must show exactly two modes. Preparing the change, the unit, G15 and the page, locally; nothing is pushed until the owner has answered how the change is carried.
- 2026-12-24T03:21Z Prepared, nothing pushed.
  - The change to the program is one commit on 1fded7c in the scratch clone; the project's own tests pass with it (161 of 161).
  - In a VM of our image a class device from a scratch module was written through the unit's sandbox; without the new unit lines the write fails.
  - G15 has the new step: it fails with 0.30 and with 1fded7c, and passes with the change.
  - Unit, udev rule, G15 and the page are committed locally on base/power-class. The element's pin waits for how the change is carried.
- 2026-12-24T03:21Z blocked: Waiting for how the change to the program is carried (the owner's call)
- 2026-12-24T03:25Z OS coordinator: the change to the program, our unit, the rule and G15's new part are read whole and accepted. Nothing is pushed.
  - A computer gets the modes it really has: two where its profile has two, three where it has three.
  - What is left takes one step after the owner's answer: the fork, the element's pin, one full run.
- 2026-12-26T03:42Z unblocked
- 2026-12-26T03:42Z reworded: May we keep a small fork of the program behind the power modes? The program is power-profiles-daemon. Two changes of a few lines each are waiting for this, and both have been tried on real computers. **A low-power mode on a MacBook Air.** The program only takes a computer that has a third, faster mode. The MacBook Air has two, because it has no fan. **Smoother scrolling on PCs** (T1575). Between two frames the processor slows down, so the next frame takes longer. Leaning a little more to speed while plugged in makes an app's slowest frames much shorter, and at rest the computer draws what it draws today. The program's license is the GPL, and you decided that this repository holds no GPL files. So the changes cannot lie here as patches. I recommend the fork. You chose the same for the Mac's kernel. It needs your yes because it is a new public repository in the organization. Without it, the PC change is still possible as a second program of ours beside the first. That one is built, but it is far larger, runs as root, and the two can overwrite each other. (1: A small fork of our own, with these two changes; 2: The same, and we also propose both changes to the project now, in public; 3: No fork: the MacBook Air has no power modes for now, and PCs get our second program)
- 2026-12-26T11:50Z answered: What program is this? Does it really make sense to use that program as base or should we do a rewrite inspired by it (clean room) like we did for sound?
- 2026-12-26T11:51Z The owner's question, "What program is this? Does it really make sense to use that program as base or should we do a rewrite inspired by it (clean room) like we did for sound?":
  - It is power-profiles-daemon, the program behind the three power modes on most Linux desktops. A menu asks it for "power saver", "balanced" or "performance", and it writes the matching settings of the processor and the firmware.
  - It is about 6,200 lines of C under the GPL. We use a small part: three of its settings and four words of its interface. Its three extra actions, its holds and its placeholder are switched off or blocked by us already.
  - Both changes that were waiting for a fork are in the part we use, and a third is likely.
  - So a small service of our own makes more sense than a fork, and the coordinator recommends it. No fork is made, and no GPL file is needed.
  - It keeps the public name and interface, so that what other programs ask goes on working.
  - Clean room: written from the kernel's public documentation, the interface's public description and our own measurements, by somebody who has not read that program.
  - Until it is ready, the program of today stays in the image.
- 2026-12-26T13:31Z blocked: Waits for T1620, our own service for the power modes, which replaces the program this task was about. It closes when that one is in the image and works on the laptop.
- 2026-12-26T20:41Z blocked: T1620, our own service for the power modes, is on main. This closes with the look on the laptop.
- 2026-12-26T21:42Z checked: rouge/power-modes.bst includes upstream /sys/class/platform-profile class support (post-0.30 main commit or vendored patch)
- 2026-12-26T21:42Z checked: power-profiles-daemon.service ConditionPathExistsGlob and ReadWritePaths cover /sys/class/platform-profile without widening /sys access unnecessarily
- 2026-12-26T21:42Z checked: G15 tests /sys/class/platform-profile and bare-metal M1 exposes power-saver and balanced via org.freedesktop.UPower.PowerProfiles
- 2026-12-26T21:42Z done

## Result

The service in question is our own now (T1620, D431), and it speaks to this kind of file from the start: no patch to the older program was needed.

On an M1 laptop with main's image it offers power saver and balanced, and each choice arrives and goes back. A test on made-up files holds it (G15).
