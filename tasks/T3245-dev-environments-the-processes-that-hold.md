---
id: T3245
title: Dev environments: the processes that hold an environment's network stand apart from what runs in it
status: queued
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T10:43Z
parent: T3199
---

## Goal

The helpers that keep an environment's network are in a control group of their own, apart from the containers of that environment.

It is a tidier arrangement, and it concerns one environment's own network only. It comes after the network of its own has landed (T3199).

## Done when

- [ ] The helpers run in a group that holds nothing of the containers
- [ ] A stop, an idle end and a sign-out still leave no process behind
