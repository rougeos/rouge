---
id: T1928
title: Agents: the service that offers an app's actions to an agent
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T02:55Z
parent: T1613
---

## Goal

The system's part of how agents use apps: one service for each person that holds the tools an agent sees, the permissions, the log and the stop (spec 38 and D437).

It comes after the framework's declaration, which is what it offers to agents. Until the question, the mark and the stop exist (piece 5), it is in test images only, with its permissions in a file.

## Done when

- [ ] In a test image an agent in a closed environment finds what two of our apps declare, runs an action and reads an answer; an app that was not allowed gives nothing
- [ ] Nothing but the environment's own socket leads to it, no app can call another through it, and it has read limits for memory, calls and message sizes
- [ ] Both outside readings are done before it merges
- [ ] Tried: which apps of the most used ones open a second window in a running copy, and which pass on the token of the start that opened it
