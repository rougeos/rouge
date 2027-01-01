---
id: T2562
title: Apps: a package lists which of its files should sync between computers
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T19:01Z
blocked: Waits for the owner's answer, Q148
---

## Goal

An app's package can list the few files that should follow a person to their other computers, such as saved games. Everything that is not on the list stays where it is.

Today saved games and gigabytes of downloaded maps lie side by side in the app's data folder, and nothing tells them apart. A later sync between computers (D149) would have to carry all of it, or ask the person.

Example: a racing game's saved seasons are a few kilobytes, and the tracks it downloaded are several gigabytes. Only the first are worth carrying to another computer.

The Flatpak coordinator passed the idea on from the owner on 2026-12-29, without hurry: a folder that is always carried, or a small file in the package with patterns.

The coordinator's recommendation: the file in the package, not the folder. Existing games choose their own places, and many replace a file by renaming a new one over it, which breaks a link into another folder.

The owner prefers one list, `sync`, to two lists of what to keep and what can be fetched again (passed on by the Flatpak coordinator, 2026-12-29).

History and backup do not read the list. They keep what they keep today.

Nothing is decided about sync yet (Q148), and nothing in the system reads the file. Packages may carry a draft, marked as version 0, which may still change.

## Done when

- [ ] The format is settled with the owner, as part of what our cloud services are (Q148)
- [ ] A few games in Flatport carry it, and it fits how each of them keeps its files

## Log

- 2026-12-29T08:36Z The draft has one list now, as the owner prefers: what is on it syncs, everything else does not. The Flatpak coordinator has it.
- 2026-12-29T08:54Z Tried on paper with eight games that keep their saves on the computer: one list of files and folders is enough for all of them.
  - Three rules come out of it. A file with a sign-in in it is never listed. Neither is one that points into files that are not listed. And a game's world is a database that the running game writes to, so a later sync takes it only when the game is closed, or from a snapshot.
  - Four entries are being checked again by the Flatpak coordinator.
- 2026-12-29T08:55Z The four entries are checked in the games' own sources by the Flatpak coordinator. Three files did hold a sign-in and are off the lists; one was missing from a list and is on it now.
  - One case that a list of files cannot solve: a racing game keeps its story progress and its online sign-in in the same file, so that progress stays on one computer.
- 2026-12-29T19:01Z blocked: Waits for the owner's answer, Q148
