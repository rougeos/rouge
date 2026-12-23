---
id: T638
title: Files — Where should safe rename support live?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T06:11Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T635
---

## Goal

Files needs one rename operation that cannot replace an existing item, even if another program creates a conflicting name during the rename.

The JavaScript rename call can replace the destination. Linux provides an atomic operation that can refuse a collision.

## Choice

Where should we put the native operation that lets Files rename an item without overwriting another one?

I recommend a small Kit filesystem API. It could serve Files and future save dialogs, runs inside the app’s existing permissions, and adds no background service.

A Files-only helper keeps Kit smaller, but needs its own packaging and may duplicate the operation later. New Folder can proceed independently.

1. Add a small reusable operation to Kit
2. Keep the native operation in Files
3. Ship New Folder first and defer rename

Lean: 1

## Done when

- [ ] Record where to expose the native operation, confirm the delivery path and assign the implementation.

## Log

- 2026-12-23T06:11Z started
- 2026-12-23T06:11Z asked: Where should we put the native operation that lets Files rename an item without overwriting another one? I recommend a small Kit filesystem API. It could serve Files and future save dialogs, runs inside the app’s existing permissions, and adds no background service. A Files-only helper keeps Kit smaller, but needs its own packaging and may duplicate the operation later. New Folder can proceed independently. (1: Add a small reusable operation to Kit; 2: Keep the native operation in Files; 3: Ship New Folder first and defer rename)
