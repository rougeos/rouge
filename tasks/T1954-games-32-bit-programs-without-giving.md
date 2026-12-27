---
id: T1954
title: Games: 32-bit programs without giving them the kernel's 32-bit side
status: in-progress
owner: t1954-32bit
area: os
created: 2026-12-27
updated: 2026-12-27T05:26Z
parent: T1668
---

## Goal

Many older games, and parts of the game stores themselves, are 32-bit programs. On our system an app may not run them: they reach an old part of the kernel that a hostile program could use against the computer.

The owner, 2026-12-27, on whether the person should be asked for it (T1668, point C): "For 32 bit programs, is there no way to VM/emulate this to avoid the problem? I don't want to ask for now, let's do more research first."

So this is a reading and a few small trials, and nothing is built. It asks whether such a program can run without the computer's own kernel ever seeing its 32-bit calls: in a small virtual machine, through a translator, or in another way.

It also asks how real the risk is, and whether Wine's newer way (32-bit Windows games on 64-bit libraries) already covers most games.

## Done when

- [ ] A page says how each way works (a small virtual machine, a translator, Wine's 64-bit way, a narrower filter), what it costs in speed, memory and work, and on which graphics cards
- [x] It says which part of today's games and game stores still needs 32-bit programs, with a count or a source
- [x] It says what the risk is that the ban keeps out, from the kernel's own history
- [ ] One recommendation for the owner, in plain words

## Log

- 2026-12-27T04:53Z started
- 2026-12-27T04:53Z Started: reading repo sources, then Flatpak's filter, Wine WoW64, Steam, VMs, translators, compat-entry faults; small trials in rouge-base only.
- 2026-12-27T04:57Z Finding (source read): Wine's 64-bit way (upstream and Proton 11) still makes a 32-bit system call (set_thread_area through int 0x80) for every 32-bit program and thread; trial under Flatpak's rules running in an x86_64 VM inside rouge-base.
- 2026-12-27T05:00Z Measured (x86_64 VM in rouge-base, Flatpak 1.18.6's rules): a jump into 32-bit code passes the filter; the 32-bit call Wine makes is killed; the 64-bit modify_ldt is refused. Real Wine run next.
- 2026-12-27T05:04Z Reading done: VMs (native context AMD/Intel/Apple, Venus only on Nvidia), translators (none practical on x86), Steam (client 64-bit since Nov 2026, a helper and games still 32-bit), compat-entry faults from kernel and NVD records.
  - PCGamingWiki's query API refused automated reading; no reliable count of 32-bit games found.
- 2026-12-27T05:20Z Measured: a second small filter that lets through only the two 32-bit calls Wine makes (set_thread_area, modify_ldt) works on the test program and kills the others. Real Wine 11.23: 64-bit programs run under all filters; the 32-bit run is being repeated (the test's Windows folder was cut off half made).
- 2026-12-27T05:26Z checked: It says which part of today's games and game stores still needs 32-bit programs, with a count or a source
- 2026-12-27T05:26Z checked: It says what the risk is that the ban keeps out, from the kernel's own history
