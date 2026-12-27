---
id: T1668
title: Games: what large online games need from the system, and what a game mode is
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-27T04:53Z
---

## Goal

People who play games should be able to use this system, big online games with anti-cheat included.

Owner, 2026-12-26, as the branding coordinator relays it: "Omarchy managed to get Fortnite running. Let's see what we can do so that we can also appeal to gamers. Our DE will probably have a dedicated game mode to allocate as much resource as possible to the running game."

This is a reading first, nothing is built. It asks what such games need from a system, what we have already (a verified start, a security chip, a signed kernel), and what goes against our own rules.

The hard point is known: an anti-cheat that wants a service of its own on the system, outside a sandbox, meets the rule that only the system's own programs run there (D413). That would be the owner's question.

The game mode itself was named by the owner with D182; its tuning side is T274.

## Choice

How far do we go for games like Fortnite?

How it works. Fortnite runs on Linux since 2 December, as a beta. Its cheat protection starts only on a computer whose start-up it trusts: the key that signed the system must be on a list that Epic keeps, and Epic alone decides who is on it. While the game runs, a closed program of Epic's watches the whole computer, with full rights and outside any sandbox.

What that means for us. Most of the technical demands we meet already, or could with small changes. Two things stand in the way: Epic has to accept our key, and your rule says that only the system's own programs run outside a sandbox.

What it does not decide. Riot's games and EA's newer ones do not run on any Linux. Games with the older protections (the first Easy Anti-Cheat, BattlEye) run on Linux where their maker allows it, and nothing was found that they ask of the system. Whether they work inside our sandbox is not tried yet.

Four points:

a) Fortnite itself. Recommended: keep the door open. We do the cheap parts that are good for everyone anyway, promise nothing, and look again when other games take up the new protection. The other ways: aim for it now, or say no.

b) A game maker's closed program outside the sandbox. Recommended: no, your rule stays as it is. If you ever want Fortnite, the least bad form is an optional part that we deliver and sign, off until the person turns it on.

c) Game stores such as Steam. They need two things that no app gets today: 32-bit programs (many older games are) and game controllers. Recommended: the system asks the person once, for that one app. 32-bit code opens more of the kernel to a hostile program, so not every app should have it.

d) Game mode. Recommended: it starts by itself when a game fills the screen, with a visible sign and a way to turn it off. It holds back notifications and updates; full processor speed only when plugged in.

One caution: Epic's own two announcements could not be read by our tools, only press reports and summaries of them. Before anything costly is started on their account, a person should read them.

1. All four as recommended
2. Aim for Fortnite now: ask Epic, and allow its program as an optional part we sign
3. No special work for games for now
4. I answer point by point

Lean: 1

## Answer

- 2026-12-27T04:51Z option 4: I answer point by point; A. Yes, keep the door open. Send a message to the branding coordinator so that we plan on reaching out to Epic sooner rather than later. B. No, we won't change the rule. C. For 32 bit programs, is there no way to VM/emulate this to avoid the problem? I don't want to ask for now, let's do more research first. D. Yes. It should allocate more resources to the game and throttle other programs.

## Done when

- [x] A page says, with sources, what the anti-cheat programs of the large online games ask of a Linux system, and which of it we have
- [x] It says how a store for games and its games run in a sandbox today, and what is missing on ours
- [x] It says what a game mode would do, from what other systems do and what we measured
- [x] The questions that are the owner's are listed in plain words, each with a recommendation

## Log

- 2026-12-26T13:28Z reworded the goal; it was:
  - People who play games should be able to use this system, big online games with anti-cheat included.
  - Owner, 2026-12-26, as the branding coordinator relays it: "Omarchy managed to get Fortnite running. Let's see what we can do so that we can also appeal to gamers. Our DE will probably have a dedicated game mode to allocate as much resource as possible to the running game."
  - This is a reading first, nothing is built. It asks what such games need from a system, what we have already (a verified start, a security chip, a signed kernel), and what goes against our own rules.
  - The hard point is known: an anti-cheat that wants a service of its own on the system, outside a sandbox, meets the rule that only the system's own programs run there (D413). That would be the owner's question.
  - The game mode itself is T274 and Q212.
- 2026-12-26T13:28Z started
- 2026-12-26T13:29Z Part 1 (anti-cheat on Linux): Epic's Linux beta of Fortnite and its second Easy Anti-Cheat are public and confirmed by several outlets; its makers' pages refuse automated reading, so requirements come from search summaries and distribution pages. Now on parts 2 and 3.
- 2026-12-26T13:32Z Parts 1 to 3 read: the Linux requirements of Epic's second anti-cheat, the other vendors' positions, and what store packages of game launchers ask for in a sandbox. Now on parts 4 to 6.
- 2026-12-26T13:33Z Study written: all six parts and four questions for the owner. Handed to the area's coordinator.
- 2026-12-26T13:42Z asked: How far do we go for games like Fortnite? How it works. Fortnite runs on Linux since 2 December, as a beta. Its cheat protection starts only on a computer whose start-up it trusts: the key that signed the system must be on a list that Epic keeps, and Epic alone decides who is on it. While the game runs, a closed program of Epic's watches the whole computer, with full rights and outside any sandbox. What that means for us. Most of the technical demands we meet already, or could with small changes. Two things stand in the way: Epic has to accept our key, and your rule says that only the system's own programs run outside a sandbox. What it does not decide. Riot's games and EA's newer ones do not run on any Linux. Games with the older protections (the first Easy Anti-Cheat, BattlEye) run on Linux where their maker allows it, and nothing was found that they ask of the system. Whether they work inside our sandbox is not tried yet. Four points: a) Fortnite itself. Recommended: keep the door open. We do the cheap parts that are good for everyone anyway, promise nothing, and look again when other games take up the new protection. The other ways: aim for it now, or say no. b) A game maker's closed program outside the sandbox. Recommended: no, your rule stays as it is. If you ever want Fortnite, the least bad form is an optional part that we deliver and sign, off until the person turns it on. c) Game stores such as Steam. They need two things that no app gets today: 32-bit programs (many older games are) and game controllers. Recommended: the system asks the person once, for that one app. 32-bit code opens more of the kernel to a hostile program, so not every app should have it. d) Game mode. Recommended: it starts by itself when a game fills the screen, with a visible sign and a way to turn it off. It holds back notifications and updates; full processor speed only when plugged in. One caution: Epic's own two announcements could not be read by our tools, only press reports and summaries of them. Before anything costly is started on their account, a person should read them. (1: All four as recommended; 2: Aim for Fortnite now: ask Epic, and allow its program as an optional part we sign; 3: No special work for games for now; 4: I answer point by point)
- 2026-12-26T13:42Z The coordinator read the page and checked two of its claims on our own system.
  - Mouse capture: true. The compositor offers neither of the two interfaces, so no 3D game can be played with the mouse. It is T1672, the desktop's.
  - Devices held to their own memory: on, on the test PC. Replacing the running kernel: refused for unsigned ones by the lockdown, but not switched off for good. Both are T1673.
- 2026-12-26T13:43Z checked: A page says, with sources, what the anti-cheat programs of the large online games ask of a Linux system, and which of it we have
- 2026-12-26T13:43Z checked: It says how a store for games and its games run in a sandbox today, and what is missing on ours
- 2026-12-26T13:43Z checked: It says what a game mode would do, from what other systems do and what we measured
- 2026-12-26T13:43Z checked: The questions that are the owner's are listed in plain words, each with a recommendation
- 2026-12-27T04:51Z answered: option 4 (I answer point by point); A. Yes, keep the door open. Send a message to the branding coordinator so that we plan on reaching out to Epic sooner rather than later. B. No, we won't change the rule. C. For 32 bit programs, is there no way to VM/emulate this to avoid the problem? I don't want to ask for now, let's do more research first. D. Yes. It should allocate more resources to the game and throttle other programs.
- 2026-12-27T04:53Z The owner's answer is recorded as D441.
  - The game mode's half in the base is T1955; the desktop's half is told to Kit.
  - 32-bit programs: the research is T1954 and starts today.
  - The two settings that Epic's protection also asks for are on main already (T1673).
  - Branding is asked to plan the talk with Epic. Nothing is sent before the owner has seen it.
- 2026-12-27T04:53Z done

## Result

The reading is done and the owner has answered it point by point (D441). What follows from it has tasks of its own: T1954 (32-bit programs), T1955 (the game mode's half in the base), T1672 (a game holds the pointer), and branding's plan for a first talk with Epic.
