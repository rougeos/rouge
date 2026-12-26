---
id: T1170
title: Files — What should Stop do with a partly copied folder?
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T12:10Z
parent: T797
---

## Goal

Each finished file can already be in the destination when someone stops a folder copy. A second app may also have added something there. Decide what Files should offer for the folder that remains.

This covers an explicit Stop. T1163 covers the name while copying. T881 covers what Files remembers after a crash.

## Choice

You stop copying a folder after 80 of 100 files arrive. What should happen to the 80 files?

I recommend leaving the folder where it is and offering Show in Files and Move to Trash. That lets you inspect it first. Another app may have added files there, and moving the whole folder would include them.

1. Keep the folder and offer Move to Trash
2. Keep the folder and only offer Show in Files
3. Ask whether to keep it or move it to Trash each time

Lean: 1

## Answer

- 2026-12-26T12:10Z wrote: I don't understand how you would offer Move to trash. Like a dialog or something on stop? And if they don't move to trash we just keep the 80 files? What do other systems do?

## Done when

- [ ] Record the choice for a stopped folder in the Files spec. Keep the source intact and avoid acting on another folder that now has the same name.

## Log

- 2026-12-24T01:59Z started
- 2026-12-24T01:59Z Kit T1164 can distinguish a failed creation from a folder that may already exist. Moving a confirmed folder to Trash would also move anything added there by another app. Never infer that the contents are disposable from the name alone.
- 2026-12-24T01:59Z asked: You stop copying a folder after 80 of 100 files arrive. What should happen to the 80 files? I recommend leaving the folder where it is and offering Show in Files and Move to Trash. That lets you inspect it first. Another app may have added files there, and moving the whole folder would include them. (1: Keep the folder and offer Move to Trash; 2: Keep the folder and only offer Show in Files; 3: Ask whether to keep it or move it to Trash each time)
- 2026-12-24T01:59Z This is the agreed interface for Kit to build. Production Files currently accepts only regular files for copying. The stop behavior remains open.
- 2026-12-24T04:21Z T1219 left two complete files after a third ran out of space. Retrying only the third left a fourth file untouched. An edited sibling survived. Track unfinished work at the folder level even when an individual Retry succeeds. The naming and cleanup choices stay open.
- 2026-12-26T12:10Z answered: I don't understand how you would offer Move to trash. Like a dialog or something on stop? And if they don't move to trash we just keep the 80 files? What do other systems do?
