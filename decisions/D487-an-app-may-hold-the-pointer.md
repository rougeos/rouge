---
id: D487
title: An app may hold the mouse pointer, and the person always gets it back
status: decided
date: 2026-12-30
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D184]
specs:
  - specs/02-desktop-environment.md
---

# D487: An app may hold the mouse pointer, and the person always gets it back

Every app, a sandboxed one too, may hold the mouse pointer and read the mouse's own movement while its window is in front and the person has clicked in it. No question is asked. The person can always get the pointer back.

**Status:** decided on 2026-12-30.

## Who decided

The owner, answering T1672 on 2026-12-30: "Yes, for every app, with these rules". The rules were proposed by the Kit coordinator.

## Problem

In a 3D game the mouse turns the view. The pointer must not stop at the edge of the screen, and the game needs how far the mouse moved, not a place on the screen. Drawing and 3D programs need the same.

Linux has two standard interfaces for this, pointer constraints and relative pointer. The compositor offered neither, so such games could not be played. An interface offered to sandboxed apps by default is the owner's decision, one at a time (D184).

## The rules

- Only the window in front may hold the pointer, and only after the person has clicked in it.
- Every key that leads out of an app still works while the pointer is held, and so does switching to another window. Each gives the pointer back.
- The first time an app does it, a short line on the screen says how to get the pointer back.

## Options

- **Every app, with these rules:** chosen.
- **Only apps that the store lists as games:** safer against a nuisance, but a 3D program that is not listed as a game would not work.
- **A question the first time each app wants it:** the person decides for each app, but the question comes in the middle of a game's start.

## Why

An app learns how the mouse moves while its own window is in front, which it nearly knows already. At worst it is a nuisance, and one key ends it. The other ways cost a program that does not work, or an interruption, for little more safety.

## What it costs

- An app can hide the pointer and keep it in its window until the person uses a key that leads out. The line on the screen is what tells a person who does not know the key.
- The compositor has to give the pointer back in every case: another window in front, the lock, a question of the desktop, the app's end.
