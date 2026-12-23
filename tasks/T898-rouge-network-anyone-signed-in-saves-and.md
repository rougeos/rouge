---
id: T898
title: rouge-network: anyone signed in saves and forgets networks, and nobody reads a password
status: queued
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T15:46Z
parent: T197
---

## Goal

A small system service through which any signed-in person saves, changes and forgets a network of the computer, and which never gives a password back (D411; T197, step 3).

NetworkManager has one right for adding a shared network and for reading its password, so no account may hold that right.

The setup user of a new computer uses the same service (T863).

## Done when

- [ ] A second person joins what the first saved, and neither can read the password by any call
- [ ] A sandboxed app is refused, and so is a program of an account that is not signed in
- [ ] The setup user can save a network before any account exists
- [ ] Both outside harnesses have read the whole, and their findings are weighed

## Log

- 2026-12-23T15:46Z A correction by the coordinator: D411 in the goal is not a decision yet. The number is kept for the owner's answer to T197.
  - This service is needed only if NetworkManager is the answer.
