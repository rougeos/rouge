---
id: D277
title: With Command chosen, apps of other makers get it too, and a new computer starts by its keyboard
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D257]
specs:
  - specs/02-desktop-environment.md
---

# D277: With Command chosen, apps of other makers get it too, and a new computer starts by its keyboard

A new computer starts with Command or Control by its keyboard, and the setup asks nothing. For a person who chose Command, it works in apps of other makers too: the desktop hands them the Control form of the shortcut. An app can say that it follows the choice itself, and is then left alone.

**Status:** decided by the owner on 2026-12-28, in task T1796. It is being built.

## Context

[D257](D257-command-or-control-for-shortcuts.md) gave each person the choice of Command or Control and left two things open: which one a new computer starts with, and what Command does in apps of other makers, which know only Control. In a trial, Command with a letter typed the letter in such apps, over the selected text.

## The options

1. **By the keyboard at the start** (Command on a Mac's, Control on a PC's), **and translation** in other apps: copy, paste, save, undo, new tab. In terminals only copy and paste, so that Control-C still stops a program. Recommended, and chosen.
2. **The same, and the setup asks** which of the two.
3. **In others' apps only copy, cut and paste.**
4. **Others' apps keep Control.**

For translation spoke one habit everywhere, as on a Mac. Against it: in some apps the guess will be wrong, and their own menus go on writing Ctrl+C.

## The owner's answer

> Yes to both; Yes we can virtualize the key, but maybe we could make it a flatpak flag whether the app supports the system info on default key or not, and that decides if we virtualize or not. No settings for now. For our own terminal, even if CTRL was chosen, I still want CTRL+C and CTRL+V to work directly to copy and paste. The trick will be to only handle as COPY when text is selected.

## What was decided

- A new computer starts by its keyboard, and the setup asks nothing.
- With Command chosen, apps of other makers get Command by translation. With Control nothing is translated.
- A flag in an app's package says that the app follows the choice itself. Without it, the desktop translates.
- There is no list of exceptions in Settings for now. This is how the owner's "No settings for now" is read.
- Our own Terminal takes Control-C and Control-V for copy and paste, whatever was chosen. Control-C copies only when text is selected.

Programs that run outside a sandbox are not translated for. This is the coordinator's ruling.

## Why

The argument put with the suggestion was one habit everywhere, as on a Mac. The owner gave no reason of their own, for that or for the flag.

## What it costs

- In some apps the translation will be wrong, and a person has no list of exceptions to correct it with.
- Other apps' menus still write Ctrl.

## Links

- [command-key.md](../kit/docs/proposals/command-key.md)
