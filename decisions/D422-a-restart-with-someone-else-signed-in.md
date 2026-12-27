---
id: D422
title: A restart or a shutdown while someone else is signed in needs an administrator
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D112]
specs:
  - specs/34-session.md
---

# D422: A restart or a shutdown while someone else is signed in needs an administrator

When another person is signed in too, restarting the computer or shutting it down asks for an administrator's password, or for an administrator's fingerprint or the like where the computer can check one. The question names who is signed in ("Marie is signed in") and says nothing of what they are doing.

**Status:** decided on 2026-12-26 by the owner, answering task T878 with the second of three options, against the recommendation. Not built.

## Context

Several people can be signed in at once, and a restart ends everyone's programs. What the others had not saved is lost.

## The owner's answer

> option 2: Ask for an administrator's password; (Or biometric auth). Also, we can just say "Marie is signed in", no need to describe what they're doing.

## The options

1. Say who is signed in and with what work under way, and let the person at the screen decide. Recommended, because someone at the screen can hold the power button in any case, and because a person who is no administrator could then still restart a shared computer.
2. Ask for an administrator's password. Chosen.
3. Refuse until the other person signs out.

## Why

The owner gave no reason beyond the answer. What had been said for this option in the question: it is safer for the person who is away, and it stops a child or a guest from restarting the family computer the proper way.

## What it costs, and what follows

- Someone who is no administrator cannot restart a shared computer the proper way while another person is signed in. The power button remains, and what it does to unsaved work is worse.
- An administrator at the screen gives their own password too. This is the coordinator's reading of "ask for an administrator's password".
- With nobody else signed in, nothing is asked beyond the person's own unfinished work.
- What another person has under way is not shown, so it is not sent to the desktop either.
- Firmware being written holds a restart, whoever asks.
- This is the first thing a fingerprint may stand for. Everything else it might unlock is still undecided.

## Links

- [specs/34-session.md](../specs/34-session.md)
- [D112](D112-administration.md), what administrators do; [D404](D404-a-folders-shrink-is-made-cheap-and-leaves-the-sign-out.md), the end of a session
