---
id: D174
title: "A quick launcher with very fast search: apps first, then files through an index service, with arithmetic and unit conversion"
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D175, D99]
refines: []
specs:
  - specs/00-vision.md
---

# D174: A quick launcher with very fast search

The desktop has a quick launcher whose search is very fast. It finds apps at first, then files on disk through an indexing service, and it does simple operations such as arithmetic and unit conversion.

**Status:** decided on 2026-12-18 by the owner, as a need of the desktop. Its form is not decided; nothing is designed or built ([Q168](../specs/open-questions.md)).

## The decision, in the owner's words

> "To add to the DE needs: quick launcher with blazing fast search. For apps at first, but also indexing service to find files on disk. Also should be able to do simple operations like math + unit conversion."

And on its form, the same day:

> "Haven't decided yet if we'll go more for a spotlight type thing, or more of a gnome type UI."

And on what comes first in its design:

> "Spotlight these days on mac is extremely slow, we'll have to design the whole thing for speed speed speed from the ground up."

## Options considered, and why

The owner stated this as a need. The one reason given is about how it is built, not whether: today's Spotlight on macOS is "extremely slow", so ours is designed for speed from the ground up. Speed is therefore the first constraint of the design, ahead of how much it can search. One choice was named and left open: a launcher in the manner of macOS's Spotlight (a panel over whatever is on screen) or in the manner of GNOME (an overview of the whole screen, with search in it). The desktop's reference for behaviour is the classic macOS guidelines ([D063](D063-the-classic-macos-guidelines-are-the-ux-reference.md)); the owner has not said that this settles the form, so it does not.

## What it costs, and what is not known

The orchestrator's observations.

- **Speed is the first constraint, by the owner's words, so every later addition is judged against it.** A source of results that cannot answer within the target is not shown late in the same list; it is left out, or shown apart, or made fast first. The slowness the owner names in Spotlight is the usual end of a launcher that gained sources one at a time.
- **"Blazing fast" needs a number.** The launcher is judged from the key press to results on screen, and from each key typed to updated results. Those times have to be targets that are measured in every build, as the desktop's other speed targets are; otherwise it gets slower one feature at a time.
- **Being that fast means being ready before it is asked.** The list of apps and the index of files have to be in memory or a step away from it when the key is pressed. That is a standing cost in memory, and for files a standing cost in disk and battery, which sleep and power management are not to be traded away for ([D119](D119-sleep-and-power.md)).
- **The file index is a service of the base system, and it holds private data.** An index of a person's file names, and more so of their contents, is a summary of everything they have. It belongs inside that person's encrypted folder, so that it cannot be read while they are signed out, and it is per user.
- **What is indexed is a product choice.** Names only is small and quick to build. Contents (text inside documents, PDFs, mail) is what makes such a search feel complete, and is where most of the cost and the risk are: parsers run on every file, including files from the network.
- **What is left out has to be said.** Other users, system files, caches, apps' private data, and shares on the network (SMB, [D169](D169-great-built-in-smb.md)), where scanning a large shared volume is slow and is noticed by the people who run it.
- **Results and the sandbox.** The launcher is part of the desktop and may show anything of the user's. If apps are later allowed to ask the index, what an app may find has to follow what that app may reach.
- **Arithmetic and unit conversion** are small beside the rest, with two things to settle: the notation accepted, and currency, which needs rates from the network.
- **Later sources.** Settings, contacts, calendar, the web, and actions offered by apps are the usual next steps for such a launcher. None was asked for.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- Open design: tracker Q168; board tasks T143 (the launcher, desktop) and T144 (the file index service, base system).
