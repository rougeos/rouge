---
id: T2428
title: Accounts: what one person's programs can see of another's running ones
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T16:14Z
---

## Goal

Two people can be signed in on one computer. On Linux, a program of one person can list the running programs of the other, with their names and what they use. This is so on every ordinary Linux system. A sandboxed app sees none of it.

The question is whether our system should hide it, and what needs it today: our own services look up who calls them in the same place.

Found while preparing Task Manager for the image (T853). It holds nothing up.

## Done when

- [ ] What each account can see of another's programs is written down: names, users, processor and memory, for a program of the person and for a sandboxed app
- [ ] A proposal says what to hide, what would stop working, and what it costs
