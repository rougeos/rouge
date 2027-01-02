---
id: T3199
title: Dev environments: each has a network of its own, closed to the computer's programs and to each other
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T07:50Z
parent: T2939
---

## Goal

Build D584. The owner, 2027-01-02: "Always closed; I think we might open it to linked app later, but for now let's start closed."

A program in an environment reaches the internet and other computers at home. It reaches no program on the computer outside of it, and no other environment. The browser and the person's apps still reach what listens inside.

The trial showed how (T2939): a network for each environment, made when its engine starts, and one extra rule for the network's own addresses. Two environments may use the same port; the one that started first is reached.

## Done when

- [ ] From inside an environment, and from a container started in it, nothing on the computer and nothing of another environment answers: every way the trial tried is a test, on both processors
- [ ] The browser and an app of the person's reach a server inside, also one that listens on 127.0.0.1 alone
- [ ] Names, downloads and other computers at home work from inside, also after a change of network and after sleep
- [ ] List says when a port is not reached because another environment has it
- [ ] Both outside readings are done and the specs say what is built

## Log

- 2027-01-02T07:50Z started
