---
id: D441
title: A game mode gives the game more of the computer, and no game maker's program runs outside the sandbox
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D182, D190]
specs:
  - specs/00-vision.md
---

# D441: A game mode gives the game more of the computer, and no game maker's program runs outside the sandbox

A game that fills the screen gets more of the computer, and other programs get less. The door stays open for the large online games with strict cheat protection, and we plan to talk to Epic early. The rule that only the system's own programs run outside a sandbox stays as it is, for them too. 32-bit programs stay blocked while other ways to run them are looked for.

**Status:** decided on 2026-12-27 by the owner, answering task T1668 point by point. Nothing of the game mode is built.

## Context

The owner wants people who play games to be able to use this system. Epic's Fortnite runs on Linux as a beta since December 2026, and its cheat protection sets the hardest conditions:

- It starts only on a computer whose start-up it trusts. The key that signed the system must be on a list that Epic keeps, and Epic alone decides who is on it.
- While the game runs, a closed program of Epic's runs beside it as a service of the system, and the first announcement also names small programs in the kernel (eBPF). An administrator installs the part that lets a sandboxed game reach that service. Epic does not say which rights the service has, or whether it could work from inside a sandbox.

Most of the technical conditions are met: a signed and locked-down kernel, no other kernel loaded while it runs, devices held to their own memory. The two that are left are Epic's list and our rule that only the system's own programs run outside a sandbox ([D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md)).

Game stores raise a question of their own. Many older games are 32-bit programs, and no app may run those today ([D190](D190-app-permissions-first-rulings.md)): they use an old part of the kernel that a hostile program could turn against the computer.

This rested on press reports and on summaries of Epic's two announcements, since Epic's own pages could not be read by our tools at the time. An agent read both announcements and Epic's guide for players on 2026-12-30, and the second point above was corrected: it had said that the program watches the whole computer with full rights. The decision is unchanged. A person still reads the pages before anything costly is started on their account.

## The decision, in the owner's words

- **Games like Fortnite.** "Yes, keep the door open. Send a message to the branding coordinator so that we plan on reaching out to Epic sooner rather than later."
- **A game maker's program outside the sandbox.** "No, we won't change the rule."
- **32-bit programs.** "For 32 bit programs, is there no way to VM/emulate this to avoid the problem? I don't want to ask for now, let's do more research first."
- **Game mode.** "Yes. It should allocate more resources to the game and throttle other programs."

The game mode that was put to the owner and accepted: it starts by itself when a game fills the screen, with a visible sign and a way to turn it off. It holds back notifications and updates. The processor runs at full speed only when plugged in.

## The options

- **Games like Fortnite:** aim for them now; keep the door open, doing the parts that are good for everyone and promising nothing; or say no. The second was recommended, and taken with one addition: to talk to Epic early.
- **A closed program outside the sandbox:** never; as an optional part that we deliver and sign, off until the person turns it on; or in every system. The first was recommended, and taken.
- **32-bit programs in game stores:** ask the person once, for that one app (recommended); give it to a short list of known stores; or refuse. None was taken: other ways are looked for first.
- **Game mode:** by itself (recommended, and taken); by a switch; or none.

## Why

The owner gave no further reason for the first two. On 32-bit programs, they would rather avoid the problem than ask the person to accept it.

## What it costs

- **Fortnite does not run as Epic's protection is built today.** It wants exactly the program that the rule refuses. So the talk with Epic is about whether another form is possible, such as a system that shows by itself that it started unchanged and runs no foreign programs. Nobody knows yet whether Epic would accept one.
- Riot's games and EA's newer ones run on no Linux, whatever we do.
- Until the research is done, older games and the parts of game stores that are 32-bit do not start.
- Our own interface still comes first ([D182](D182-the-compositor-and-our-interface-come-first.md)). The coordinator's reading: more for the game is taken from other programs, never from the way back to the desktop.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- What is open about the game mode: tracker Q169. Board tasks: T1668 (the reading), T1954 (32-bit programs), T1955 (the game mode's share of the computer), T1672 (a game holds the pointer).
