---
id: T723
title: Files — Should moving a file to Trash remove it from ordinary app access?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T10:27Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T721
---

## Goal

Decide how much of Trash an app with general access to Home should see. T721 covers the trade-offs. The OS review of which files an app may send to Trash stays in Q179.

Start with files in Home. If an item cannot move safely, leave it where it is. Offer another name or location if putting it back would overwrite a file or the original folder is gone.

## Choice

When I move a document to Trash, should apps with general access to my files still be able to browse it and see where it came from?

I recommend keeping Trash private. A regular folder in Home would be simpler, but an app with access to Home could browse or change its contents. OS is checking how to keep moves fast while protecting Trash.

I propose starting with Home, Undo and Put Back. If a move is unsupported, leave the original alone. If a restore would overwrite another file, offer a different name or folder. Leave permanent deletion and automatic cleanup for a later decision.

1. Keep Trash private from ordinary app access
2. Let apps with access to Home see Trash too

Lean: 1

## Done when

- [ ] Record the owner’s expectation for access to discarded items and their original locations. Confirm the first scope for moving and restoring files.
- [ ] Update the Files plan and coordinate the required storage and move operations with OS and Kit.

## Log

- 2026-12-23T10:27Z started
- 2026-12-23T10:27Z asked: When I move a document to Trash, should apps with general access to my files still be able to browse it and see where it came from? I recommend keeping Trash private. A regular folder in Home would be simpler, but an app with access to Home could browse or change its contents. OS is checking how to keep moves fast while protecting Trash. I propose starting with Home, Undo and Put Back. If a move is unsupported, leave the original alone. If a restore would overwrite another file, offer a different name or folder. Leave permanent deletion and automatic cleanup for a later decision. (1: Keep Trash private from ordinary app access; 2: Let apps with access to Home see Trash too)
