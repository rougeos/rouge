---
id: T2329
title: A small server that answers "am I online?"
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T10:58Z
parent: T751
---

## Goal

A computer that joins a network can ask a small server of ours "am I online?" (D453, the owner, 2026-12-28 on T751: "Both as recommended").

The question has two halves: a plain web request, which a hotel's network can catch, and the same over HTTPS, which it cannot fake. Only a right HTTPS answer means online.

The program that asks comes first and is tried against a server that the test makes itself (T751). This task is the real server: where it runs, under which name, what it costs, and that it keeps nothing about a single request. Place, name and cost go to the owner with a recommendation before anything is set up.

## Done when

- [ ] A short page: two or three places it could run, with the cost of each, what happens when it is away, and what its operator can see
- [ ] The owner has chosen the place and the name
- [ ] It answers from a pinned, public source in this repository, and keeps no line about a single request; both shown by a test
- [ ] A development image asks it, and the menu tells "No internet" from "Connected"

## Log

- 2026-12-28T10:58Z A page about the server is with the coordinator: what it has to do, the rule for its addresses, what happens when it is away, three kinds of place with their cost. The place and the name are the owner's to choose.
