---
id: T3200
title: Dev environments: the default one has Homebrew and Podman in it, and a person's own user
status: queued
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T07:33Z
parent: T2939
---

## Goal

Build the default environment that the owner asked for on 2026-12-31: Ubuntu with Homebrew, Podman and a few common tools, where a container started inside can use every file of its environment.

It starts from our own Ubuntu toolbox image (T3103) and comes after the network of its own. What the trial found, T2939: commands run as a normal user whose files are the person's outside; containers inside get a place of their own on the disk.

To settle first: what becomes of an environment that exists already, whose commands run as root and whose home is now kept (T3153).

## Done when

- [ ] A new default environment has Homebrew and Podman ready at its first prompt, on both processors
- [ ] A container started inside mounts any file of its environment, and what it writes into a project belongs to the person
- [ ] docker compose and a build of ours run inside
- [ ] An environment made before keeps working, and it is written what moves and what does not
- [ ] Both outside readings are done and the specs say what is built
