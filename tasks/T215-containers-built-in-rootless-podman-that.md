---
id: T215
title: Containers built in: rootless Podman that real images run on, tested in every build
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-19T09:41Z
---

## Goal

Brick 7 of the plan (specs/os-plan.md). The owner, 2026-12-18: 'we're going to need robust, builtin container support. Probably through podman? We can discuss the details.'

It is also the ground under pillar 6 (all dev environments run in containers; no terminal on the main system) and, later, under the agents' environments (spec 05).

Where the image stands, measured on the lab desktop the same day:
- Podman 6.2.1 is in the image with crun, conmon, netavark, pasta and fuse-overlayfs;
- a signed-in user ran a container, with its storage inside the user's folder (config/xdg/data/containers) and nothing written at the folder's root;
- but accounts have no subordinate user and group ranges, so Podman falls back to a single mapping, which breaks most real images (anything that installs packages or has more than one user inside).

Nothing tests containers in a build.

To design with the owner before building:
- who containers are for first (dev environments; services of other teams; agents later),
- what the user touches since there is no host terminal (the desktop's terminal opening straight into an environment),
- compatibility with Docker's tools (the per-user API socket, compose, dev containers in editors: this is also the clean answer to editors from Flathub that today ask for host commands, T091),
- the graphics card inside a container (Nvidia through CDI),
- system-wide containers or per-user only,
- where images come from and which are trusted,
- and how container storage is counted against the space set aside for a user's folder.

## Done when

- [ ] The owner's choices on the points above recorded as a decision
- [ ] Every account has its own subordinate ID ranges, kept across restarts; real images run rootless (a package install inside, several users inside)
- [ ] A container part in the VM suite of every build: run, build, network and published ports, a folder of the user shared in, limits, sign-out with containers running, storage inside the user's folder only
- [ ] The per-user API socket and what a sandboxed editor needs to reach it, without host commands
- [ ] The graphics card in a container on the lab desktop (Nvidia)

## Log

- 2026-12-19T09:41Z From the services brick (T213): the caller check classes a process of a person's rootless container as that person when the service's socket is shared into the container (subordinate IDs are refused).
  - Whether containers get a class of their own in the rule, as a restriction, is decided here with the containers design
