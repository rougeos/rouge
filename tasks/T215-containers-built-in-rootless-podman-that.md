---
id: T215
title: Containers built in: rootless Podman that real images run on, tested in every build
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-22T01:34Z
blocked: waiting for the owner's answer
waiting: the owner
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

## Choice

Containers are the next brick, and the task starts with your choices. Seven points, each with my lean. Answer point by point, or take the leans.

C1. Who they are for first.
Lean: dev environments. Other teams' services stay OS services (brick 5), and agents' environments come later on the same ground.

C2. What a person touches, since the main system has no terminal.
Lean: the desktop's terminal opens straight into an environment. Each account gets one default environment, made the first time a terminal is opened; more can be added.

C3. Docker's tools.
Lean: yes. Podman's per-user API socket is on, so docker, compose and editors' dev containers work against it unchanged. It is also the clean answer for editors from Flathub that ask for host commands today.

C4. The graphics card inside a container.
Lean: yes, Nvidia included, through the standard device description (CDI) that the image generates at start. Asked for per container, never given by default.

C5. System-wide containers, or per person only.
Lean: per person only for now. Nothing of the system runs in a container.

C6. Where images come from.
Lean: any registry a person names, as with Docker. A short name (ubuntu, node) resolves to Docker Hub, because every guide assumes it. No trust list of ours for now.

C7. Storage.
Lean: inside the person's folder, as today, so it counts against that person's space with no rule of its own. Deleting the account deletes its images.

What starts without waiting for you: every account gets its own subordinate ID ranges (without them most real images fail), and a container part in every build's VM tests.

1. Take all seven leans
2. I answer point by point

## Done when

- [ ] The owner's choices on the points above recorded as a decision
- [ ] Every account has its own subordinate ID ranges, kept across restarts; real images run rootless (a package install inside, several users inside)
- [ ] A container part in the VM suite of every build: run, build, network and published ports, a folder of the user shared in, limits, sign-out with containers running, storage inside the user's folder only
- [ ] The per-user API socket and what a sandboxed editor needs to reach it, without host commands
- [ ] The graphics card in a container on the lab desktop (Nvidia)

## Log

- 2026-12-19T09:41Z From the services brick (T213): the caller check classes a process of a person's rootless container as that person when the service's socket is shared into the container (subordinate IDs are refused).
  - Whether containers get a class of their own in the rule, as a restriction, is decided here with the containers design
- 2026-12-21T23:27Z asked: Containers are the next brick, and the task starts with your choices. Seven points, each with my lean. Answer point by point, or take the leans. C1. Who they are for first. Lean: dev environments. Other teams' services stay OS services (brick 5), and agents' environments come later on the same ground. C2. What a person touches, since the main system has no terminal. Lean: the desktop's terminal opens straight into an environment. Each account gets one default environment, made the first time a terminal is opened; more can be added. C3. Docker's tools. Lean: yes. Podman's per-user API socket is on, so docker, compose and editors' dev containers work against it unchanged. It is also the clean answer for editors from Flathub that ask for host commands today. C4. The graphics card inside a container. Lean: yes, Nvidia included, through the standard device description (CDI) that the image generates at start. Asked for per container, never given by default. C5. System-wide containers, or per person only. Lean: per person only for now. Nothing of the system runs in a container. C6. Where images come from. Lean: any registry a person names, as with Docker. A short name (ubuntu, node) resolves to Docker Hub, because every guide assumes it. No trust list of ours for now. C7. Storage. Lean: inside the person's folder, as today, so it counts against that person's space with no rule of its own. Deleting the account deletes its images. What starts without waiting for you: every account gets its own subordinate ID ranges (without them most real images fail), and a container part in every build's VM tests. (1: Take all seven leans; 2: I answer point by point)
- 2026-12-21T23:27Z started
- 2026-12-22T00:52Z Coordinator: the part that needs no decision of the owner's is started with an agent on base/containers: subordinate ID ranges for every account, and a container part in the VM tests, written first and seen to fail. Nothing that depends on C1 to C7 is built. Its pushes name their jobs; the full run is batched by the coordinator
- 2026-12-22T00:57Z Started (delegated agent): worktree build/worktrees/containers, branch base/containers. Reading /etc handling, the shadow tools and the account service first.
- 2026-12-22T00:58Z What the image does today (read in the sources):
  - /etc is a transient overlay in memory (bootc setup-root-conf.toml, mount = transient); /var is a tmpfs. Anything written to /etc is gone at the next start.
  - The image ships empty /etc/subuid and /etc/subgid (freedesktop-sdk's shadow element creates them).
  - newuidmap and newgidmap (shadow 4.20.4) get cap_setuid+ep and cap_setgid+ep in freedesktop-sdk's shadow initial script; the integrity state check prints them, and swap-kernel checks they survive flattening. No setuid bit needed.
  - nsswitch.conf has no subid line, so shadow reads the two files; Podman reads them too.
  - systemd 261.5 has no support for subordinate ranges in its user database (checked its source); its UID table leaves 0x70000000 to 0x7FFDFFFF unused.
  - Sign-out ends the user's slice, but waits only for processes with the account's own ID: a container process running as a subordinate ID would not be waited for.
- 2026-12-22T00:58Z Proposal: where the ranges live and how they are given.
  - A (lean): the account service writes /etc/subuid and /etc/subgid at its start and after every change to the records, from a fixed rule on the account's ID: start = 0x70000000 + (ID - 1000) x 65536, 65536 IDs. That is spec 04's existing row ('generated each boot from a fixed rule on the UID').
  - It sits in systemd's unused block, clear of system users, dynamic users, nspawn's and nsresourced's container ranges and the foreign range, and below 2^31. It covers IDs 1000 to 5093 (4094 accounts at once); an account above that gets no range, and this is logged.
  - Nothing new is stored, so there is no new format and nothing for a rollback to misread. The same ID gives the same range after a restart, an update, a rollback, and a folder taken back in.
  - Reuse: an ID given out this boot goes to no new account until the next start (a list in /run). Outside a folder, only memory file systems can hold the old account's files.
  - B: ranges given out and stored in the machine area. Any slot can be used, but it means a new stored format and a rollback hazard, and a folder taken back in would no longer match its files.
  - C: a libsubid NSS module of ours. It needs no file, but it is a new library loaded into a program with file capabilities. Out.
  - D: systemd's user database: nothing in 261.5.
- 2026-12-22T01:07Z Each check seen to fail on today's main image: base run 50929931264, aarch64 TEST image in a local VM (os/tools/mac-vm), guest script os/tests/containers-guest.py run by hand.
  - CT1: /etc/subuid is empty; podman unshare's uid_map is the single line '0 1001 1', and Podman says: 'no subuid ranges found for user ct1 in /etc/subuid ... Using rootless single mapping into the namespace. This might break some images.' The capabilities are there: newuidmap cap_setuid=ep, newgidmap cap_setgid=ep.
  - CT2: podman build fails at its RUN step with 'chown: changing ownership of /data/by-1000: Invalid argument'. No image, no container with several users.
  - CT3: there are no ranges to compare, so the overlap checks fail; newuidmap refuses even the account's own range (it has none).
  - CT5 and CT6: no image to run, so no container is running at sign-out. The storage place and the folder's root were already right.
  - CT7: after ct2 (ID 1002) is wiped, a new account ct3 gets ID 1002 again in the same boot: today an ID is reused at once.
- 2026-12-22T01:21Z Pushed the test part alone to base/containers (0ea993d8, [skip ci]); one accounts job on main's image (base run 50929931264), parts CT: accounts run 50943830722, to see the checks fail through the real harness on x86_64.
  - Locally, the fixed service binary run in place of the image's (a drop-in in /run) passes CT1 to CT8 on the same aarch64 image, a restart included.
- 2026-12-22T01:22Z Pushed the service change (62fd3a53, [accounts]): base run 50943916461, the x86_64 image and the accounts jobs only (part CT is in the O job).
- 2026-12-22T01:34Z Accounts run 50943830722 (part CT alone, on main's x86_64 image from base run 50929931264, scripts from 0ea993d8) failed, as it should.
  - CT1 to CT8 failed for the reasons seen in the VM: no lines in /etc/subuid, a single mapping, the build's chown refused with 'Invalid argument', no image, so nothing to run or keep after the restart, and ID 1002 given again after a wipe.
  - The harness itself works: two boots in 109 s.
