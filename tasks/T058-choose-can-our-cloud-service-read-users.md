---
id: T058
title: Choose: can our cloud service read users' data?
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T02:24Z
---

## Goal

Cloud services will let apps sync data between a user's machines, with a self-hosted server as an alternative to ours (D149, D150).

One choice shapes the whole design and should be made before anything is built on it: whether our service can read what users store.

If it holds only data encrypted with keys that stay on the user's machines, we cannot read it, a breach of our servers leaks nothing readable, and the self-hosted server can be the same code;

but we cannot recover data for a user who loses every device and their recovery key, and server-side features (search, web access, sharing by link) are much harder.

If the service can read the data, those features are easy and recovery is possible, and users must trust us with their files. Tracker Q148(b).

## Choice

Can our cloud service read the data users sync, or does it hold only data it cannot decrypt?

1. Only data it cannot decrypt (keys stay on the user's machines)
2. It can read the data
3. Per kind of data: decide when the design is proposed

Lean: 1

## Answer

- 2026-12-17T02:20Z option 3: Per kind of data: decide when the design is proposed

## Log

- 2026-12-17T02:16Z asked: Can our cloud service read the data users sync, or does it hold only data it cannot decrypt?
  - (1: Only data it cannot decrypt (keys stay on the user's machines); 2: It can read the data; 3: Per kind of data: decide when the design is proposed)
- 2026-12-17T02:20Z answered: option 3 (Per kind of data: decide when the design is proposed)
- 2026-12-17T02:24Z done

## Result

Decided when the design is proposed, per kind of data. Noted in tracker Q148: the cloud proposal lists each kind of data and proposes for each whether the service can read it.
