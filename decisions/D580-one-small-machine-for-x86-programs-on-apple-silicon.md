---
id: D580
title: Programs for Intel and AMD processors run on Apple Silicon Macs in one small hidden machine of the system's
status: decided
date: 2027-01-01
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D301, D400]
specs:
  - specs/37-containers.md
---

# D580: One small hidden machine for x86 programs on Apple Silicon

On an Apple Silicon Mac, a program made for Intel or AMD processors (x86) runs inside a small virtual machine that the system starts for it and ends with it. One service of the system, `rouge-microvm-4k`, does this for three users: games that Steam starts, x86 games that are packaged without Steam, and x86 containers. What was made for ARM runs outside it, at full speed.

**Status:** decided on 2027-01-01 by the owner, as the direction. Nothing is built. A trial with one game comes first (task T3112), and its figures go to the owner before any of it enters an image.

## Context

Memory is handed out in pages. Our system for Apple Silicon uses pages of 16 KiB, as the hardware asks. Most x86 programs, and FEX, the program that translates them for ARM, expect pages of 4 KiB and fail. The page size belongs to the kernel, so such a program needs another kernel under it, and that means a virtual machine.

[D301](D301-apple-silicon-x86-containers-deferred.md) put x86 containers on Macs off, and named this small machine as the way to take when they are wanted. The question came back with Steam, whose maker now has a client for ARM that translates only the games.

## What the owner decided

- **For Steam:** "Ok. But so for Steam we'll be able to use the Arm client, and only have that special service called when it wants to run a game on fex?"
- **For containers and other games:** "Ok. Then yeah let's use the same solution with Fex for containers. And also let the flatpak coordinator know that we can use that service not only for steam Arm but also for games on arm that we package ourselves (with + proton, same setup as Steam, just without Steam)."
- **Elsewhere:** "And let's make sure we do it in a way that also works when the service is not available (on other linux distros on Snapdragon for example)."
- **The name:** "Maybe rouge-microvm-4k?"

## Options considered

1. **One service of the system, called for the program that needs it (chosen).**
2. **The virtual machine inside each app's package.** The package would then need the computer's virtual machine device, which no app gets here.
3. **Emulating 4 KiB pages in our kernel for one process.** Rejected in D301: more than a hundred changes to the kernel's memory code that its project has not taken.
4. **A translator that works without a virtual machine** (QEMU for containers, Box64 for games). Slower, or some programs fail.
5. **Later, or never.** That was D301's answer for containers.

## Why

An app keeps no right to start virtual machines, and the one program that has it is ours. Steam itself, and everything else made for ARM, pays nothing. One service to build and to check serves all three.

## What follows from it

- **The machine gets what the calling app has and nothing more:** its folders, windows, sound, controllers and network rules.
- **A package works without the service.** On a computer with 4 KiB pages the game and the translator run directly inside the app's sandbox, on any Linux system.
- **The translator is for all ARM computers,** the small machine only for those with larger pages.

## What it costs, and what is accepted

- A hidden virtual machine in a system that has none otherwise, with a kernel of its own that has to be kept up to date.
- Measured on a MacBook Air with M1, without windows: half a second to the first command, about 120 MB of memory while it runs and none otherwise, and about 40 MB more in the Mac's image. Plain computing takes about 1.4 times as long as the same program made for ARM, and compiling 9 to 11 times.
- A service with such rights is a target. It is read by outside reviewers before it is merged.

## Open

- **Whether a game in the machine can reach the Steam client outside it.** They share memory, which does not cross into another machine. If that cannot be carried over, a part of Steam or the whole client runs in the machine too. An x86 game packaged without Steam does not have this problem, so it can be tried first.
- **Graphics, sound and controllers** in the machine, and their speed. Not tried.
- **When.** After the owner works on the Mac every day and after the trial of Steam on an x86 computer (T1954).

## Links

- [specs/37-containers.md](../specs/37-containers.md).
- [D301](D301-apple-silicon-x86-containers-deferred.md), [D400](D400-containers-first-choices.md). Tasks T3112, T2977 and T604.
