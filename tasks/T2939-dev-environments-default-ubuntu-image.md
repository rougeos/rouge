---
id: T2939
title: Dev environments: default Ubuntu image with Homebrew, nested Podman, UID mapping, and container networking
status: done
owner: t2939-research
area: os
created: 2026-12-31
updated: 2027-01-02T07:33Z
parent: T2353
priority: high
---

## Goal

Research and prototype the developer-environment container architecture before locking the default image and container-engine design (related to T2353, T2867, T2937, T2726).

Owner, 2026-12-31:

"I think we should plan on our default env image to include homebrew and podman. With maybe a few common other tools preinstalled. On a ubuntu base perhaps since that's what people are used to? What do you think?"

"Hmm... the overlayfs part is annoying. That's gonna trip a lot of things if the child container can't just arbitrarily mount anything from its parent."

"Also, we still need networking features to work only between containers that share a same parent (would we enforce that through tags?). Many questions that need answers."

"How does uid mapping work anyway, because if I modify a file in-container, I don't want to not be owner as my main user. So we have to map users all the way down?"

Investigate and trial the following in a real Rouge VM (x86_64 and aarch64):
- Default environment image: Ubuntu LTS base with Homebrew (Linuxbrew), podman, and core CLI tools, built and pinned multi-arch; persistence of Homebrew and installed packages across folder/image changes.
- UID mapping all the way down: --userns=keep-id non-root dev user (required by Homebrew and keeps host UID ownership on ~/user project folders) plus subordinate UID slicing under D198 for nested containers.
- True nested rootless Podman-in-Podman (with a bind-mounted inner container store under ~/config/environments/<id>/ to avoid overlay-on-overlay) vs. sibling containers: verify arbitrary parent mounts (-v /tmp/..., -v ~/.cache/...), podman run, docker compose, os/tools/bst (BuildStream), and exposing the environment's engine socket (DOCKER_HOST) to linked editors.
- Container networking boundaries: per-parent / per-environment isolation (structural separate engines/networks vs. shared rouge-person-net localhost for browser access, plus port collisions between environments).

End with a concise, cold-reader-checked decision question in the owner's Tasks inbox presenting the measured findings and choices before building the default image or changing rouge-env.

## Choice

May a program in a dev environment connect to programs that run on your computer outside of it?

A dev environment is a separate Linux for your projects, with its own programs. It sees only the folders you gave it. You can have several.

One direction always works: what you start inside, you can open from outside. A website you are building in an environment opens in your browser.

This question is about the other direction. Sometimes a project needs something that runs on the computer itself and not in the environment, for example a database app, or an app that runs an AI model. Today every environment can connect to those, and also to what your other environments are serving.

On 31 December you wrote in this task that networking should "work only between containers that share a same parent". So environments will be closed to each other in any case. What is left to decide is the computer's own programs.

(1) Closed, and you can open it for single programs. In Settings you pick an environment and add what it may connect to: a name for you to recognize, and the port number that the program tells you, for example 5432 for a database. The environment then has to be started again, so terminals and servers that run in it end. Your files stay.
(2) Always closed. It is the simplest and the safest. A project that needs a database runs it inside the environment, which works as well as outside.
(3) Open to every program on the computer, as today. There is nothing to set. But something you installed in an environment and should not have trusted could connect to them too.

The internet and other computers in your home can be reached in all three. You can change your mind later: nothing that is stored depends on it.

I would choose answer 1. It is closed until you say otherwise, and people who keep a database or an AI model outside can still use it. It costs us one small list in Settings. Until you answer, we build it closed, as in answer 2, and the list can be added at any time.

1. Closed, and I can open it for single programs
2. Always closed
3. Open to every program on the computer

Lean: 1

## Answer

- 2027-01-02T07:32Z option 2: Always closed; I think we might open it to linked app later, but for now let's start closed.

## Thread

- 2026-12-31T12:59Z agent: The trials you asked for are done, and all four of your ideas work. Measured on arm64, in a virtual machine with our system; a run on x86_64 has just started.
  - Ubuntu with Homebrew and Podman: yes, as the default. We may not publish a changed Ubuntu under its name, so your computer sets it up itself from the official one, the first time. That took about 70 seconds and 340 MB here. Twelve usual tools came from Homebrew ready-made, also on arm64.
  - A container started inside sees every file of its environment, from any folder. The overlay problem is gone: the inner containers get a place of their own on the disk.
  - Files stay yours. What an environment or a container in it writes into your projects as its normal user or as a container's root belongs to you. Two cases differ, as on any Linux: a file made with sudo, and one made by a third user inside a container.
  - Networks: each environment gets its own, so containers reach each other only inside the same one. That is by construction and not by tags. Two environments can both use port 3000; your browser gets the one that started first, and Settings should say so.
  - The toolbox images of other distributions: Universal Blue's exist for x86_64 only, and Fedora's and Ubuntu's have no Podman set up for this. We take over their good ideas, such as the manuals.
  - I plan to build it this way, after image 37. If something in it is not what you want, say so here. One thing is yours to decide: it is in your inbox.

## Done when

- [x] Trial nested rootless Podman-in-Podman with --userns=keep-id, D198 subuid slicing, and a bind-mounted inner container store in a Rouge VM (arbitrary parent mounts, host file ownership, compose, and os/tools/bst)
- [x] Assess Ubuntu LTS + Homebrew + Podman + core dev tools as the default multi-arch Rouge environment image (size, arm64 bottle support, persistence, and maintenance)
- [x] Define the container networking isolation model (parent-scoped container networks vs. browser localhost access and cross-environment isolation) and DOCKER_HOST for linked editors
- [x] Post a cold-reader-checked decision question in the owner's Tasks inbox with measured tradeoffs and a recommendation before implementation

## Log

- 2026-12-31T11:36Z assigned: t2939-research
- 2026-12-31T11:37Z started
- 2026-12-31T11:37Z Read the specs, D198 and the environments service; next: a trial harness in rouge-base (own account), then questions 1 and 2
- 2026-12-31T11:40Z Trial (rouge-base, real rouge-env engine of a copy, podman 5.8.9): Podman nested in the main container works on btrfs with native overlay, when the image's newuidmap uses file capabilities, seccomp is widened, /proc is unmasked and /dev/net/tun is given; no capability added
- 2026-12-31T11:44Z Owner, 2026-12-31: "For the default image: we can also look at the \"toolbox\" image that other distros ship."
- 2026-12-31T11:44Z The owner, 2026-12-31: "For the default image: we can also look at the "toolbox" image that other distros ship."
  - Added to the research: the toolbox images of Ubuntu, Fedora and Universal Blue, as they are and as a base for ours.
- 2026-12-31T11:44Z Trial: the nested and the sibling variant both pass mounts, build with several users, compose, ports and docker clients; files written by a nested container as root stay the person's on the host. The sibling variant does not see paths of the main container's image (-v /opt/x fails)
- 2026-12-31T11:48Z Trial: with nested Podman, os/tools/bst (privileged, buildbox, bubblewrap) builds only when the main container is privileged (inside the rootless engine view); the narrow option set fails on sysfs. Next: user ID ranges, network
- 2026-12-31T11:48Z Trial: UID map confirmed end to end (nested root and dev are the person on the host; nested other users are subordinate IDs; 65,534-owned files fit in D198's 65,536). sudo in the environment creates files that are not the person's. Growing an account's range keeps old files. Today's engine fails on short image names through its socket (read-only home)
- 2026-12-31T11:50Z Network trial: a network per environment made with pasta below the person's works: published ports reach the browser (also 127.0.0.1-only servers), a second environment's port 3000 is silently not published until the first ends, apps on the person's localhost are reached at 169.254.1.3, which also reaches other environments' published ports; no throughput cost
- 2026-12-31T12:01Z Real Rouge arm64 VM (Podman 6.2.1, the image's own rouge-env): keep-id fails there (the engine's view cannot look the account up, so the map is wrong); the same map given explicitly with --uidmap/--gidmap works
- 2026-12-31T12:03Z Rouge arm64 VM: the nested variant passes the whole script with the narrow options except os/tools/bst, which passes with a privileged main container; host owners are the person for nested root; a network per environment behaves as in the trial machine, DNS included. VM stopped and removed. Next: default image and toolbox images
- 2026-12-31T12:09Z Trial done; results and a draft question are with the coordinator. Arm64 only (trial machine and Rouge VM); x86_64 not run. Default image: Universal Blue's toolboxes are x86_64 only; Homebrew on arm64 installed 12 usual tools from bottles; publishing a changed Ubuntu image raises a name question under Canonical's policy. Trial account, VM and containers removed
- 2026-12-31T12:09Z Correction to the earlier line on short image names: seen on the trial machine only; in the Rouge VM a short name pulled normally
- 2026-12-31T12:10Z First results, measured on arm64, in a real virtual machine of ours too. Read by the coordinator.
  - Podman inside the environment works. A container started there can mount any file its environment has, and needs no new right on the computer.
  - Files in project folders stay the person's, also when a container inside writes them as root. A file made with sudo is not, as on any Linux.
  - Each environment can have its own network, so two of them can both use port 3000. The browser reaches the one that came first.
  - Homebrew works on arm64: 12 usual tools came ready-made. Universal Blue's toolbox images exist for x86_64 only.
  - Now: a smaller opening for the containers inside, both parts together, and Ubuntu set up on the person's own computer, since a changed Ubuntu may not simply be published under its name. The owner is asked after that.
- 2026-12-31T12:11Z Follow-up trials started: a narrower main container than privileged, nesting and a network per environment together (closed by default), a default image built on the person's computer, other images
- 2026-12-31T12:40Z Follow-up: a privileged main container with the default syscall filter plus sethostname runs the whole script, bst and a nested privileged container. A network per environment with nothing opened: the other environment was reached through the person network's IPv6 link-local address until the environment's network refused link-local traffic; then nothing of it is reached. Next: the same in the Rouge VM
- 2026-12-31T12:57Z Follow-up in the Rouge arm64 VM: with a network per environment and nothing opened, the whole script, bst and nesting pass (names need the environment's own resolver address); a default image built on the machine from the pinned Ubuntu image and a dated package snapshot takes about 70 s and 340 MB, two builds have the same packages, a cut connection leaves only the base image and a second try succeeds. Debian and Fedora images work after one step of ours. VM and trial account removed
- 2026-12-31T12:58Z Second round done; results and a rewritten draft question are with the coordinator. x86_64 still not run: a script for one hosted run is ready
- 2026-12-31T12:59Z asked: May a program in a dev environment connect to programs that run on your computer outside of it? A dev environment is a separate Linux for your projects, with its own programs. It sees only the folders you gave it. You can have several. One direction always works: what you start inside, you can open from outside. A website you are building in an environment opens in your browser. This question is about the other direction. Sometimes a project needs something that runs on the computer itself and not in the environment, for example a database app, or an app that runs an AI model. Today every environment can connect to those, and also to what your other environments are serving. On 31 December you wrote in this task that networking should "work only between containers that share a same parent". So environments will be closed to each other in any case. What is left to decide is the computer's own programs. (1) Closed, and you can open it for single programs. In Settings you pick an environment and add what it may connect to: a name for you to recognize, and the port number that the program tells you, for example 5432 for a database. The environment then has to be started again, so terminals and servers that run in it end. Your files stay. (2) Always closed. It is the simplest and the safest. A project that needs a database runs it inside the environment, which works as well as outside. (3) Open to every program on the computer, as today. There is nothing to set. But something you installed in an environment and should not have trusted could connect to them too. The internet and other computers in your home can be reached in all three. You can change your mind later: nothing that is stored depends on it. I would choose answer 1. It is closed until you say otherwise, and people who keep a database or an AI model outside can still use it. It costs us one small list in Settings. Until you answer, we build it closed, as in answer 2, and the list can be added at any time. (1: Closed, and I can open it for single programs; 2: Always closed; 3: Open to every program on the computer)
- 2026-12-31T12:59Z The coordinator read the second round. The owner is asked one question (may an environment connect to the computer's own programs) and was told the rest of the plan in the thread.
  - Two things the trial found and repaired: one environment could reach another through a special address of the network, and names were not found. Both become checks when it is built.
  - Still open: x86_64 (one public run is started), and what happens to an environment that exists already.
- 2026-12-31T13:06Z The run on x86_64 passed whole (gh-52968980204): the default environment set up twice in 82 and 70 seconds with the same packages, Homebrew and its 12 tools ready-made, containers inside, and a build of ours with its privileged container.
  - It used the test computer's own Podman and not our system, so it shows the design on that processor and not our image.
- 2026-12-31T22:31Z priority: high
- 2027-01-02T07:32Z answered: option 2 (Always closed); I think we might open it to linked app later, but for now let's start closed.
- 2027-01-02T07:33Z checked: Trial nested rootless Podman-in-Podman with --userns=keep-id, D198 subuid slicing, and a bind-mounted inner container store in a Rouge VM (arbitrary parent mounts, host file ownership, compose, and os/tools/bst)
- 2027-01-02T07:33Z checked: Assess Ubuntu LTS + Homebrew + Podman + core dev tools as the default multi-arch Rouge environment image (size, arm64 bottle support, persistence, and maintenance)
- 2027-01-02T07:33Z checked: Define the container networking isolation model (parent-scoped container networks vs. browser localhost access and cross-environment isolation) and DOCKER_HOST for linked editors
- 2027-01-02T07:33Z checked: Post a cold-reader-checked decision question in the owner's Tasks inbox with measured tradeoffs and a recommendation before implementation
- 2027-01-02T07:33Z done

## Result

Tried and decided. The owner, 2027-01-02: "Always closed; I think we might open it to linked app later, but for now let's start closed." It is recorded as D584.
Two tasks build it:
- T3199: each environment has a network of its own. It reaches the internet, and nothing on the computer outside of it. It comes first.
- T3200: the default environment with Ubuntu, Homebrew and Podman.
