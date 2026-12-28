---
id: T1954
title: Games: 32-bit programs without giving them the kernel's 32-bit side
status: in-progress
owner: t1954-translator
area: os
created: 2026-12-27
updated: 2026-12-28T14:20Z
parent: T1668
---

## Goal

Many older games, and parts of the game stores themselves, are 32-bit programs. On our system an app may not run them: they reach an old part of the kernel that a hostile program could use against the computer.

The owner, 2026-12-27, on whether the person should be asked for it (T1668, point C): "For 32 bit programs, is there no way to VM/emulate this to avoid the problem? I don't want to ask for now, let's do more research first."

So this is a reading and a few small trials, and nothing is built. It asks whether such a program can run without the computer's own kernel ever seeing its 32-bit calls: in a small virtual machine, through a translator, or in another way.

It also asks how real the risk is, and whether Wine's newer way (32-bit Windows games on 64-bit libraries) already covers most games.

## Choice

Steam does not run on our system today. May we try whether games run well enough in a virtual machine?

You asked: "it's not the game itself that's 32b, just the launcher?" For games made in the last ten years or so, yes. The game is 64-bit, and so is Steam's own window. Only the small program with which Steam starts each game is 32-bit. That one program is enough to stop every Steam game on our system.

Older games are different: many made before about 2015 are 32-bit themselves.

So there are two ways out for the newer games:
- Valve, who make Steam, turn that small program into a 64-bit one. The newer games would then probably run here at full speed, without a virtual machine. But Valve say that the program is meant to be 32-bit today, and name no date.
- We run Steam in a virtual machine. That does not depend on Valve, and it covers old games too.

This question is only about a trial of the second way. You see the results before anything is built for people.

Why we stop 32-bit programs at all: for them, Linux keeps a second, old set of about 450 system functions. At least 20 security holes were found in it over ten years, so we switch that old set off for all apps. On 27 December you said about this rule: "No, we won't change the rule." A virtual machine keeps the rule. Steam and its games would run in a second, small Linux inside a window. There the old functions are on. On your real system they stay off.

What the virtual machine would cost if we build it later:
- Months of work.
- Slower games than on the same computer without it. On Apple laptops about 20 %. For PCs nobody has published a figure, so the trial measures it.
- Computers with an Nvidia card lose the most: speed, and probably features such as DLSS.
- With 8 GB of memory, big new games will hardly fit.
- Some online games will probably refuse to start.

The trial runs free games on the test PC, which has an Nvidia card: each game once with the virtual machine and once without. No Steam, no account and no terms to accept. So it shows how fast games are in there, not yet that Steam works. Good enough would be, in my view, a game that loses no more than a fifth of its speed.

A second, smaller thing that you can decide apart: old Windows games that come from somewhere else than Steam. Wine, the program that runs Windows games on Linux, needs only two of the 450 old functions. We could switch on those two, only for Wine and apps built on it, and leave the rest off. This would be a small exception to your rule. We tried it with a small Windows program, and it ran. The risk is small but not zero: three holes were found around these two over the years.

1. Both: try the virtual machine, and allow the two functions for old Windows games
2. Only the trial of the virtual machine. The rule stays without an exception
3. Only the two functions for old Windows games. Steam waits until Valve changes its program
4. Leave both until after the first release

Lean: 1

## Answer

- 2026-12-28T13:06Z wrote: Could we build a sort of rosetta-like translation layer for 32 bit apps?

## Thread

- 2026-12-28T13:07Z agent: Yes, probably, and it could turn out better than the virtual machine. You need not answer the question about the virtual machine now.
  - Rosetta has to translate every instruction of a program, because Apple's processors do not understand Intel's. Our case is easier: Intel and AMD processors still run 32-bit instructions themselves, at full speed. Only what the program asks of Linux has to be translated, from the old functions into the normal ones.
  - Your rule stays as it is, without an exception. The translator would run inside the app's own sandbox, and the old functions stay off.
  - For newer Steam games only a few small parts are 32-bit, above all the program that starts each game. The game itself would run as it does anywhere else, with the full speed and features of an Nvidia card.
  - Old games that are 32-bit themselves need much more of it, because their graphics have to be translated too. That would be a later step.
  - On Macs we need a real translator for Intel games anyway. An open project for ARM processors, FEX, does both parts there, and we may be able to use its second part here.
  - What we do not know yet: how much work it is, and whether Steam runs with it. We found nobody who has built this for Linux programs on a PC. Wine works in a similar way for Windows programs.
  - Next: a small trial on our build machine, without Steam, with a few small 32-bit programs. Then I come back with what it showed, and the virtual machine as the other choice.
- 2026-12-28T13:19Z owner: Ok for the trial.
- 2026-12-28T13:22Z agent: Thank you. The trial is running. I come back with what it showed.

## Done when

- [x] A page says how each way works (a small virtual machine, a translator, Wine's 64-bit way, a narrower filter), what it costs in speed, memory and work, and on which graphics cards
- [x] It says which part of today's games and game stores still needs 32-bit programs, with a count or a source
- [x] It says what the risk is that the ban keeps out, from the kernel's own history
- [x] One recommendation for the owner, in plain words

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
- 2026-12-27T05:29Z Coordinator: the emulated machine must go through build/locks/heavy, 30 min at most. The running one is ended once Wine's setup in it is on disk; one more run under the lock.
- 2026-12-27T05:34Z checked: A page says how each way works (a small virtual machine, a translator, Wine's 64-bit way, a narrower filter), what it costs in speed, memory and work, and on which graphics cards
- 2026-12-27T05:34Z checked: One recommendation for the owner, in plain words
- 2026-12-27T05:34Z Page finished: build/t1954/page.md.
  - Measured with real Wine 11.23 and Flatpak's rules: a 32-bit Windows program is killed today, runs with multiarch, and runs with a filter letting through only set_thread_area and modify_ldt.
  - None of the four store launchers uses Wine's new way by default, so the slot needs them switched over; Steam gets nothing from it.
  - Recommendation: the two-request slot for Wine games, a small virtual machine for Steam after a trial. Not committed, not done.
- 2026-12-27T05:34Z asked: 32-bit programs and Steam: may we try a small virtual machine, and keep the old way in closed for every app? You asked whether a virtual machine or an emulator could avoid the problem. Partly, yes. This is what the research found. How it works. The core of the system has a normal way in, which today's programs use, and an old second one for 32-bit programs, with about 450 requests of its own. At least 20 known faults in Linux could only be reached through the old one, so it is closed for apps. Old Windows games are nearly free of it. In its newer mode, Wine (the program that runs Windows games on Linux) needs only two of those 450 requests. We could let just these two through. In our trial a small 32-bit Windows program then ran, and every other old request we tried was still stopped. The game launchers do not use the newer mode by default, so we would switch it on for them; that part is not tried yet. Steam is the hard case. Steam itself is a 64-bit program since November, but a small helper that starts every game is still 32-bit. So today no Steam game starts on our system, not even a 64-bit one. Valve says that this is as intended, and gives no date for a change. A small virtual machine would solve that. Steam and its games would run in a small computer inside yours, where the old way in is open, and your own stays closed. What it costs: - Months of work. - Some speed and memory. The only good figure is from Apple laptops: about 20 % slower. For ordinary PCs we found none. - Nvidia is the weak point: graphics go through a slower path, and features such as DLSS are probably lost. - With 8 GB of memory, big new games will hardly fit. - Some online games will probably refuse to start there. An example. Marie installs a Windows game from 2008 with a game launcher: it should start, and she is asked nothing. She installs Steam: it opens in its own small computer, and her games there run somewhat slower. What the trial would be: the test PC has an Nvidia card, so it shows the hardest case first. Free games only, no Steam, no account and no terms to accept. We measure speed, memory and start time, and you see the numbers before anything is built. Emulating the old requests without a virtual machine is not usable on ordinary PCs today: we found nothing finished. (1: Try the small virtual machine on the test PC and bring me the numbers; prepare the opening for the two requests; no app gets the whole old way in (Recommended); 2: Only the opening for the two requests, for old Windows games; Steam waits until Valve changes its helper; 3: Give Steam alone the whole old way in, after a question to the person; 4: Leave all of it for later, after the first release)
- 2026-12-28T09:20Z reworded: Steam does not run on our system today. May we try to run it inside a small virtual machine? You decide only about a trial. You see its numbers before anything is built for people. The problem: Linux has an old way in for 32-bit programs. It has had at least 20 known security holes that could be reached no other way, so our system closes it for all apps. You said that this rule stays. Steam still needs it, because a small helper that starts every game is a 32-bit program. So no Steam game starts, and Valve, who make Steam, give no date for a change. You asked whether a virtual machine could avoid this. It can: Steam and its games would run in a small computer inside yours. The old way in is open in there, and stays closed on your real system. What it would cost if we build it: - Months of work. - Games run slower. On Apple laptops it is about 20 %. For ordinary PCs we found no figure, and the trial would give us one. - Nvidia cards lose the most, probably also features such as DLSS. - With 8 GB of memory, big new games will hardly fit. - Some online games will probably refuse to start. The trial: on the test PC, which has an Nvidia card, with free games. No Steam, no account and no terms to accept. Old Windows games outside Steam are an easier case. The program that runs them, Wine, needs only two of the old way's 450 or so requests. We could let those two through and keep the rest closed. A small test program ran that way. (1: Try the virtual machine and bring me the numbers, and prepare the two requests for old Windows games; 2: Only the two requests for old Windows games; Steam waits until Valve changes its helper; 3: Open the old way in for Steam alone, after asking the person; 4: Leave all of it until after the first release)
- 2026-12-28T11:16Z reworded: Steam does not run on our system today. May we try whether its games run well enough in a virtual machine? This is only about a trial. You see the results before anything is built for people. Why Steam does not run: it starts every game with a small 32-bit program. For 32-bit programs, Linux keeps a second, old set of about 450 system functions. At least 20 security holes were found in it over ten years, so we switch that old set off for all apps. On 27 December you said about this rule: "No, we won't change the rule." Valve, who make Steam, name no date for a change on their side. You also asked whether a virtual machine gets around the problem. By our research it does; with Steam itself nobody here has tried it. Steam and its games would run in a second, small Linux inside a window. There the old functions are on. On your real system they stay off. What it would cost if we build it later: - Months of work. - Slower games than on the same computer without a virtual machine. On Apple laptops about 20 %. For PCs nobody has published a figure, so the trial measures it. - Computers with an Nvidia card lose the most: speed, and probably features such as DLSS. - With 8 GB of memory, big new games will hardly fit. - Some online games will probably refuse to start. The trial runs free games on the test PC, which has an Nvidia card. No Steam, no account and no terms to accept. So it shows how fast games are in there, not yet that Steam works. Good enough would be, in my view, a game that loses no more than a fifth of its speed. A second, smaller thing that you can decide apart: old Windows games without Steam. Wine, the program that runs them on Linux, needs only two of the 450 old functions. We could switch on those two, only for apps that run Windows games, and leave the rest off. We tried that with a small Windows program, and it ran. The risk is small but not zero: three holes were found around these two over the years. (1: Both: try the virtual machine, and switch on the two functions for old Windows games; 2: Only the trial of the virtual machine; 3: Only the two functions for old Windows games. Steam waits until Valve changes its program; 4: Leave both until after the first release)
- 2026-12-28T12:59Z answered: Just so I understand: it's not the game itself that's 32b, just the launcher?
- 2026-12-28T13:03Z asked: Steam does not run on our system today. May we try whether games run well enough in a virtual machine? You asked: "it's not the game itself that's 32b, just the launcher?" For games made in the last ten years or so, yes. The game is 64-bit, and so is Steam's own window. Only the small program with which Steam starts each game is 32-bit. That one program is enough to stop every Steam game on our system. Older games are different: many made before about 2015 are 32-bit themselves. So there are two ways out for the newer games: - Valve, who make Steam, turn that small program into a 64-bit one. The newer games would then probably run here at full speed, without a virtual machine. But Valve say that the program is meant to be 32-bit today, and name no date. - We run Steam in a virtual machine. That does not depend on Valve, and it covers old games too. This question is only about a trial of the second way. You see the results before anything is built for people. Why we stop 32-bit programs at all: for them, Linux keeps a second, old set of about 450 system functions. At least 20 security holes were found in it over ten years, so we switch that old set off for all apps. On 27 December you said about this rule: "No, we won't change the rule." A virtual machine keeps the rule. Steam and its games would run in a second, small Linux inside a window. There the old functions are on. On your real system they stay off. What the virtual machine would cost if we build it later: - Months of work. - Slower games than on the same computer without it. On Apple laptops about 20 %. For PCs nobody has published a figure, so the trial measures it. - Computers with an Nvidia card lose the most: speed, and probably features such as DLSS. - With 8 GB of memory, big new games will hardly fit. - Some online games will probably refuse to start. The trial runs free games on the test PC, which has an Nvidia card: each game once with the virtual machine and once without. No Steam, no account and no terms to accept. So it shows how fast games are in there, not yet that Steam works. Good enough would be, in my view, a game that loses no more than a fifth of its speed. A second, smaller thing that you can decide apart: old Windows games that come from somewhere else than Steam. Wine, the program that runs Windows games on Linux, needs only two of the 450 old functions. We could switch on those two, only for Wine and apps built on it, and leave the rest off. This would be a small exception to your rule. We tried it with a small Windows program, and it ran. The risk is small but not zero: three holes were found around these two over the years. (1: Both: try the virtual machine, and allow the two functions for old Windows games; 2: Only the trial of the virtual machine. The rule stays without an exception; 3: Only the two functions for old Windows games. Steam waits until Valve changes its program; 4: Leave both until after the first release)
- 2026-12-28T13:06Z answered: Could we build a sort of rosetta-like translation layer for 32 bit apps?
- 2026-12-28T13:07Z The owner's question of 2026-12-28: "Could we build a sort of rosetta-like translation layer for 32 bit apps?"
  - A trial is started: 32-bit instructions run by the processor itself, and the requests translated into 64-bit ones inside the app's sandbox. The question on the virtual machine waits for its result.
- 2026-12-28T13:09Z assigned: t1954-translator
- 2026-12-28T13:10Z Translator trial started: reading FEX first, then a small prototype under the filter that refuses every 32-bit request.
- 2026-12-28T13:22Z The owner, 2026-12-28, in the thread: "Ok for the trial."
  - It is for the trial of the translation layer, small programs and without Steam. The virtual machine is not decided.
- 2026-12-28T13:48Z First result, on a real x86_64 processor: 32-bit programs, static and dynamic, start and run under the filter that refuses every 32-bit request, with nothing new allowed.
  - Threads, signals, a starter that starts a 64-bit program and waits for it and its children, Debian's 32-bit bash and Python all work. Next: speed of one request, more tests, Wine.
- 2026-12-28T14:20Z The kernel's own 32-bit side switched off for the whole machine: the small 32-bit programs still run through the translator, and the system starts them by itself.
  - Of Python's own 32-bit tests, two of 344 for starting programs still fail, because a 64-bit shell cannot find a 32-bit program where nothing is registered. Next: Wine, and Mesa's 32-bit libraries.
