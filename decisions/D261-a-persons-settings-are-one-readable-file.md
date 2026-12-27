---
id: D261
title: A person's settings are one readable file with what they changed
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/04-state-model.md
---

# D261: A person's settings are one readable file with what they changed

The image has the default values. One file in the person's folder has only what they changed. It can be read, edited, synced and given to an agent. Databases have copies.

**Status:** decided by the owner on 2026-12-27, in task T1868. It was their own proposal of 2026-12-14 (Q133). Not built: today each part keeps a file of its own.

## Context

Settings were spread over the parts that use them. The owner had proposed one file in the manner of a well-known code editor: base values in the image, the person's own file on top, and a program that applies a change the moment the file is saved.

## The options

1. **One readable file** (chosen).
2. **Settings in a database.** Safer against a bad edit, but not something a person can open.

## The owner's answer

> Yes.

## What cannot be in the file

- **What the computer needs before anyone signs in:** sleep times, the time zone, its name, the keyboard at sign-in. The file is in the person's encrypted folder and cannot be read then.
- **What gives a right:** app permissions, dev mode, who is an administrator. Every program that runs as the person could write the file.
- **Passwords and Wi-Fi keys.**

## What it costs, and what follows

- **A person can break the file.** They are told, and the last good version is used.
- **Programs of other makers read their own files.** Something has to write those from ours, one by one.
- **The files that exist today move into it:** the appearance, and the key for shortcuts ([D257](D257-command-or-control-for-shortcuts.md)) when it is built.

## Open (Q133)

- The file's name, its place and its format.
- How a value is checked, and what a program that changes one value calls.
- Which values stay on one computer when the rest is synced.

## Links

- [Spec 04](../specs/04-state-model.md): what is kept where
- [Q133](../specs/open-questions.md): the question, with the first thoughts on it
