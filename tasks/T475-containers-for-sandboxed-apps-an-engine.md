---
id: T475
title: Containers for sandboxed apps: an engine of its own for each app, tried
status: in-progress
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T13:04Z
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

## Log

- 2026-12-22T12:50Z started
- 2026-12-22T12:52Z Started. Image: the TEST/dev image of main's green base run at the commit the rouge-dev Release names (same commit), in a QEMU VM on the Mac, 4 GB and 4 cores, made with os/tools/mac-vm in a folder of its own.
- 2026-12-22T13:03Z First result, on our image (Podman 6.2.1, kernel 7.4, aarch64 VM): an instance of its own for one app works.
  - Started as the person by a user unit: podman unshare (the person's 65,536 IDs, through newuidmap), then inside it a new mount and PID namespace built with util-linux, whose root is a fresh tmpfs with only the image's /usr and /etc, the app's data, the store and the grants; old root detached.
  - podman system service on a socket in the app's runtime folder. Its own store under ~/apps/<id>/containers, native overlay, cgroupfs manager, pasta network.
  - Pulled alpine, ran it, fetched a web page from inside it.
- 2026-12-22T13:04Z bwrap first: the view built by bwrap (0.13.1, inside podman unshare) runs containers, builds and reaches the network too, but bwrap always sets NO_NEW_PRIVS and every container inherits it.
  - Seen: sudo inside a container fails ("no new privileges flag is set"), NoNewPrivs 1. Setuid inside a dev container is ordinary (sudo, su, ping in some images), so bwrap as it is does not fit.
  - The same view built with util-linux unshare, mount and pivot_root: NoNewPrivs 0, sudo works.
  - A build with several users (alice and bob, files owned by each, bob refused alice's folder) passed through the socket in both forms.
