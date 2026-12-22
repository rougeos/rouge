---
id: T475
title: Containers for sandboxed apps: an engine of its own for each app, tried
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T12:49Z
---

## Goal

The owner, 2026-12-22, answering T215: "There's also the question of how UI apps will interact with dev envs. Something like VSCode: could we allow flatpak apps to run their own podman containers (with similar sandbox at least) and manage only their own containers?"

Podman's API socket is the whole of a person's power, so a sandboxed app is never given it as it is. This task tries the way written in specs/37-containers.md (Q181): an instance of the engine per app, with its own store and socket, running inside the app's own view of the files.

It ends in an answer for the owner with what was run, not in a design alone.

## Done when

- [ ] A Podman service with its own store, started inside a mount namespace built like one app's sandbox, runs a container, builds an image and reaches the network, on main's image in a VM
- [ ] Shown by a test: a container started through that socket cannot mount a file the app itself cannot read, and cannot see another instance's containers
- [ ] What an editor's dev-container extension needs beyond the socket, tried with one real editor from Flathub under the permission ceiling
- [ ] Measured: time to start the instance, memory while idle, disk for a first image
- [ ] Whether one of the person's dev environments can be lent to an app the same way, said with what was tried
- [ ] The answer put to the owner with its limits (what more of the kernel such an app reaches), and Q181 updated
