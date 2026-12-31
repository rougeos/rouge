---
id: D456
title: Two people use an external disk together, each after opening it at the computer
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by:
  - D569
refines: []
specs:
  - specs/04-state-model.md
  - specs/16-files-app.md
---

# D456: Two people use an external disk together, each after opening it at the computer

Four rules for USB sticks and other external disks:

1. **Two people can use one disk at the same time.** Whoever sits at the computer opens it with a click, also when somebody else who is signed in has it open already. Before that click none of their apps can read it. Eject is for the whole disk: while the other person still uses it, the answer names them and nothing is cut off.
2. **A disk that holds files of other people** is opened, and shows what the rights on it allow. The owners on it are never changed.
3. **An app does not get a whole external disk** in the first version. Any folder on it, yes.
4. **Erasing and formatting** are not in the first version of Files.

**Status:** decided on 2026-12-28 by the owner, answering task T2034 (the first of three options, "All four as recommended"), as a rule that "works for now". Until the first rule is built, the person who opened a disk has it alone.

Since 2026-12-29 the click is needed only the first time: a drive asks once and then opens by itself ([D569](D569-an-external-drive-asks-once-and-then-opens-by-itself.md)).

## Context

Rouge lets a second person sign in beside the first ([D252](D252-a-second-person-signs-in-beside-the-first.md)). The first version of the disk service gave a disk to whoever opened it first, and that was the first recommendation: nobody else could read the stick. The owner asked: "Can't two people access the disk at the same time?"

A Mac and Windows let everybody who is signed in use such a disk. Whoever sits at the computer can hold the stick in their hand anyway.

## Options considered

1. **Two people together**, each after opening it at the computer. Chosen.
2. **One person at a time.**
3. **The same, and an app may also have a whole disk.** An app that holds a whole disk also holds everything that is put on it later, for other purposes.

## Why

The owner took the changed recommendation. The click keeps one thing that a Mac does not: a person's apps read nothing of a stick that this person never opened.

## What stays open, in the owner's words

> "That works for now. But for the whole "only available after click", we'll have to see how that feels in practice. Agents might want access without needing the user to click first. We also need to decide how an app requests access to an external drive."

So the click is looked at again once it can be tried on a computer. How an app asks for a drive, and how an agent uses one without a click, is question [Q402](../specs/open-questions.md).

## What it costs

- A second view of the disk for the second person, in which its files are theirs. It worked in a trial on FAT, exFAT, NTFS and ext4. The disk service becomes larger for it, and is read by both outside reviewers.
- An eject can be refused because of a person who is not at the computer.

## Where the detail lives

- [16-files-app.md](../specs/16-files-app.md), "External disks"
- [04-state-model.md](../specs/04-state-model.md), several people at one computer
- [The disk service](../os/docs/external-disks.md)
