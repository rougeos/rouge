---
id: T3115
title: Dev environments: one made from an earlier image keeps its readable name in Settings
status: queued
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T21:05Z
parent: T3103
---

## Goal

From image 44 on, new environments start from our own images, and the earlier ones leave the list (os/services/environments/image). Settings takes the readable name from that list. An environment made before then shows “mcr.microsoft.com/devcontainers/base:trixie” where it showed “Debian 13”.

Proposal: the list keeps its two earlier rows, marked as no longer offered, and the service gives them with that mark. Settings then shows “Debian 13” for an environment that has one, and leaves it out where a person chooses an image for a new environment. The names stay in one place, and the next change of images is covered too.

Apps does the part in Settings once the mark has a name. Not urgent, best in the same image as the new list.

## Done when

- [ ] An environment made from an earlier image shows its readable name in Settings on an installed image
- [ ] The earlier images are not offered for a new environment
