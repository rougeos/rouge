---
id: T2977
title: Steam on ARM64: choose compatibility path (FEX-Emu Flatpak, muvm 4K microVM, or Box64)
status: queued
owner: flatpak-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T22:50Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Decide which architecture path to take for running Steam and PC games on ARM64 computers (including 16 KB Apple Silicon Macs), so Flatport packaging and any OS-level compatibility work stay aligned.

## Choice

Which path should we take for running Steam and x86/Windows games on ARM64 computers (including Apple Silicon Macs)?

Why memory page size matters:
Valve now ships a native ARM64 Linux Steam client and Proton ARM64 (native ARM64 Wine + DirectX-to-Vulkan layers, using FEX, an x86-to-ARM instruction translator, only for x86 game code). Standard ARM64 PCs use 4 KiB memory pages and can run FEX directly. Apple Silicon Macs on Rouge use 16 KiB pages, where FEX and most x86/Windows games crash unless they run on a 4 KiB kernel.

Answers to your two questions:

(1) What is Box64 / Box32?
Box64 is a user-space translator that converts 64-bit x86 instructions into ARM instructions while a program runs (similar to FEX, the translator Valve uses). Box32 is its built-in mode for 32-bit x86 programs on 64-bit-only ARM chips like Apple Silicon. It is not a virtual machine. Instead of emulating system libraries, it hands standard libraries (graphics, audio, game controllers) over to native ARM versions, which keeps it light. It includes user-space workarounds for 16 KiB pages, so many programs run, but games and Windows/Wine memory layouts that strictly assume 4 KiB alignment can still fail, and Valve's own ARM64 Proton work targets FEX rather than Box64.

(2) Can the OS provide the small 4 KiB virtual machine transparently, like our 32-bit translator on x86?
Yes for a whole app, though not for a single program inside an app.
- Why: our 32-bit translator on x86 intercepts one program's calls to the same kernel. Memory page size belongs to the kernel itself, so any program that needs 4 KiB pages needs a 4 KiB kernel under it, and all programs of one app share that kernel.
- How it works for packages and the person: every app is started by our own service, and every Flatpak package already declares which processor it was built for. When an ordinary x86 Flatpak (such as our existing x86 Steam package) starts on a Mac, the OS can start the small 4 KiB ARM Linux machine (running FEX) and run the whole app inside it with no changes to the package, so the person sees an ordinary app. (If we instead shipped Valve's ARM64 client carrying its own translator, it looks like an ARM app, so it would need one line marking it as needing 4 KiB pages, either in the package or in a list of ours.)
- What we already measured on the M1 Air (T604, without windows): about half a second to the first x86 command, about 120 MB RAM while running and nothing otherwise, about 40 MB added to the OS image, and about 1.4x compute time compared to native ARM.
- What has not been tried yet (the larger part of the work): passing windows, the graphics card, sound, controllers, and the app's files into the small machine while keeping our app permissions enforced inside just as they are outside. We cannot promise graphics speed or estimate days before a trial.
- Two prior decisions this touches:
- D301 (2026-12-26, T604) deferred x86 containers on Macs and noted the small 4 KiB virtual machine with FEX is what we would pick up when needed. Choosing Option 1 means taking that machinery up now for games.
- The product vision puts virtual machines out of scope. Running a hidden one for compatibility is an exception only you can approve.

Shared recommendation (OS + Flatpak): Option 1 as the direction, starting with a small trial on a Mac with one free game inside the 4 KiB machine (picture and sound included) and coming back to you with real figures before committing to the full build. Scheduled after you are on the Air every day and after the x86 Steam trial on the test PC (T1954).

1. OS + Flatpak (trial first): take Option 1 as the direction, run a Mac trial with one free game inside the small 4 KiB machine (picture and sound included) after you are on the Air daily and after the x86 Steam trial (T1954), then report back with real figures
2. Package-only (4 KiB ARM64 only): package Valve's native ARM64 Steam client + FEX inside Flatpak (zero OS work, works on 4 KiB ARM64 PCs, skips 16 KiB Apple Silicon Macs)
3. Package-only (Box64/Box32): package Steam with Box64/Box32 user-space 16 KiB workarounds (no virtual machine or OS work, lower game compatibility and off Valve's FEX path)
4. Hold for now: keep Steam x86_64-only until we decide to invest in OS-level x86/4 KiB compatibility

Lean: 1

## Done when

- [ ] Owner chooses the ARM64 Steam path (or defers it)
- [ ] Follow-up Flatport and/or OS implementation tasks are filed if approved

## Log

- 2026-12-31T22:43Z asked: Which path should we take to run Steam (and x86/Windows games) on ARM64? Valve now ships a native ARM64 Linux Steam client and Proton ARM64 (native ARM64 Wine + DXVK/VKD3D, using FEX-Emu only for x86 game code). The main split is memory page size: standard ARM64 laptops/desktops use 4 KB pages, while Apple Silicon Macs on Rouge use 16 KB pages, which causes FEX-Emu and most x86/Windows binaries to crash unless run inside a 4 KB guest kernel. - Option 1 (OS + Flatport): Add a lightweight 4 KB microVM runner (muvm / libkrun with native-context GPU passthrough, like Fedora Asahi) plus FEX-Emu. Works reliably on Apple Silicon Macs as well as standard ARM64, runs Valve's exact FEX + Proton stack at near-metal GPU speed, and can later unlock other x86-only apps and games on ARM64. Requires OS-level KVM + libkrun + Mesa native-context work. - Option 2 (Flatport-only, 4 KB ARM64 only): Bundle Valve's native ARM64 Steam client + FEX-Emu inside the Flatpak. Zero OS changes and works on 4 KB ARM64 machines (Snapdragon, Ampere, etc.), but will not run x86 games on 16 KB Apple Silicon Macs. - Option 3 (Flatport-only, 16 KB workaround): Bundle Box64 + Box32 inside the Flatpak with user-space 16 KB page workarounds. No VM or OS changes, but much more fragile for Wine/Proton games and diverges from Valve's FEX direction. - Option 4 (Hold for now): Keep Steam x86_64-only until we prioritize an OS-level 4 KB compatibility runner (or optionally ship native ARM64 Steam for Remote Play and native ARM64 titles only). (1: OS + Flatport: add a muvm (libkrun) 4 KB microVM + FEX-Emu runner so Steam and Proton work reliably on Apple Silicon Macs and standard ARM64; 2: Flatport-only (4 KB ARM64): package native ARM64 Steam + FEX-Emu in Flatpak (no OS work, skips 16 KB Apple Silicon); 3: Flatport-only (Box64/Box32): package Steam with Box64/Box32 16 KB page workarounds (no VM, lower game compatibility); 4: Hold for now: keep Steam x86_64-only until we decide to invest in OS-level x86/4K compatibility)
- 2026-12-31T22:48Z answered: Give me more context on: 1. What is Box64/Box32. 2. Could the little VM for page change be transparently provided by the OS without the flatpak having to need to know anything about it? Like we automatically use our 32b translator for Steam on x86?
- 2026-12-31T22:48Z The OS's half of the owner's question back is with the Flatpak coordinator, who puts the question again.
  - The OS can start the small machine by itself for a whole app, by the processor its package is made for; an ordinary x86 package would need no change.
  - It cannot step in for one program inside an app, as our 32-bit translator does: the page size belongs to the kernel.
  - Measured in T604, without windows. Graphics, sound, controllers and files in the machine are not tried; a trial with one free game would come first. It takes up what D301 deferred.
- 2026-12-31T22:50Z asked: Which path should we take for running Steam and x86/Windows games on ARM64 computers (including Apple Silicon Macs)? Why memory page size matters: Valve now ships a native ARM64 Linux Steam client and Proton ARM64 (native ARM64 Wine + DirectX-to-Vulkan layers, using FEX, an x86-to-ARM instruction translator, only for x86 game code). Standard ARM64 PCs use 4 KiB memory pages and can run FEX directly. Apple Silicon Macs on Rouge use 16 KiB pages, where FEX and most x86/Windows games crash unless they run on a 4 KiB kernel. Answers to your two questions: (1) What is Box64 / Box32? Box64 is a user-space translator that converts 64-bit x86 instructions into ARM instructions while a program runs (similar to FEX, the translator Valve uses). Box32 is its built-in mode for 32-bit x86 programs on 64-bit-only ARM chips like Apple Silicon. It is not a virtual machine. Instead of emulating system libraries, it hands standard libraries (graphics, audio, game controllers) over to native ARM versions, which keeps it light. It includes user-space workarounds for 16 KiB pages, so many programs run, but games and Windows/Wine memory layouts that strictly assume 4 KiB alignment can still fail, and Valve's own ARM64 Proton work targets FEX rather than Box64. (2) Can the OS provide the small 4 KiB virtual machine transparently, like our 32-bit translator on x86? Yes for a whole app, though not for a single program inside an app. - Why: our 32-bit translator on x86 intercepts one program's calls to the same kernel. Memory page size belongs to the kernel itself, so any program that needs 4 KiB pages needs a 4 KiB kernel under it, and all programs of one app share that kernel. - How it works for packages and the person: every app is started by our own service, and every Flatpak package already declares which processor it was built for. When an ordinary x86 Flatpak (such as our existing x86 Steam package) starts on a Mac, the OS can start the small 4 KiB ARM Linux machine (running FEX) and run the whole app inside it with no changes to the package, so the person sees an ordinary app. (If we instead shipped Valve's ARM64 client carrying its own translator, it looks like an ARM app, so it would need one line marking it as needing 4 KiB pages, either in the package or in a list of ours.) - What we already measured on the M1 Air (T604, without windows): about half a second to the first x86 command, about 120 MB RAM while running and nothing otherwise, about 40 MB added to the OS image, and about 1.4x compute time compared to native ARM. - What has not been tried yet (the larger part of the work): passing windows, the graphics card, sound, controllers, and the app's files into the small machine while keeping our app permissions enforced inside just as they are outside. We cannot promise graphics speed or estimate days before a trial. - Two prior decisions this touches: - D301 (2026-12-26, T604) deferred x86 containers on Macs and noted the small 4 KiB virtual machine with FEX is what we would pick up when needed. Choosing Option 1 means taking that machinery up now for games. - The product vision puts virtual machines out of scope. Running a hidden one for compatibility is an exception only you can approve. Shared recommendation (OS + Flatpak): Option 1 as the direction, starting with a small trial on a Mac with one free game inside the 4 KiB machine (picture and sound included) and coming back to you with real figures before committing to the full build. Scheduled after you are on the Air every day and after the x86 Steam trial on the test PC (T1954). (1: OS + Flatpak (trial first): take Option 1 as the direction, run a Mac trial with one free game inside the small 4 KiB machine (picture and sound included) after you are on the Air daily and after the x86 Steam trial (T1954), then report back with real figures; 2: Package-only (4 KiB ARM64 only): package Valve's native ARM64 Steam client + FEX inside Flatpak (zero OS work, works on 4 KiB ARM64 PCs, skips 16 KiB Apple Silicon Macs); 3: Package-only (Box64/Box32): package Steam with Box64/Box32 user-space 16 KiB workarounds (no virtual machine or OS work, lower game compatibility and off Valve's FEX path); 4: Hold for now: keep Steam x86_64-only until we decide to invest in OS-level x86/4 KiB compatibility)
