---
id: D400
title: Containers are for dev environments first, per person, with Docker's tools working, and no terminal on the desktop is assumed
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D409, D420]
refines: []
specs:
  - specs/37-containers.md
  - specs/os-plan.md
---

# D400: Containers are for dev environments first, per person, with Docker's tools working

Containers on Rouge are rootless Podman, per person, and their first use is dev environments. Docker's tools work against Podman's per-user API socket, a graphics card can be given to a container that asks for it, images come from any registry a person names, and container storage lives in the person's folder. How a person opens a terminal into an environment, and how a sandboxed app such as an editor uses containers, are not settled.

**Status:** decided on 2026-12-22 by the owner, answering task T215.

## Context

The vision's sixth pillar is that all development happens in containers, with no terminal on the main system. On 2026-12-18 the owner asked for containers as a brick of the base: "we're going to need robust, builtin container support. Probably through podman? We can discuss the details."

Podman was already in the image. What the base lacked was built first, without waiting for these choices, because every answer needed it: each account's own range of subordinate IDs ([D198](D198-subordinate-ids-from-a-fixed-rule.md)) and a container part in every build's tests.

Seven choices remained that shape what is built next. The coordinator put them to the owner on 2026-12-22, each with a lean.

## What was asked, and the answer

The owner's answer, whole:

> option 1: Take all seven leans; C2: I'm not sure we'll have a "desktop terminal". The terminal will probably be scoped to a dev environment or something, and open within that scope. Or we'll ship a dev-env aware terminal. There's also the question of how UI apps will interact with dev envs. Something like VSCode: could we allow flatpak apps to run their own podman containers (with similar sandbox at least) and manage only their own containers?

So six leans stand as asked, and the second is changed by the owner's remark.

| | The choice | Decided |
| --- | --- | --- |
| C1 | Who containers are for first | Dev environments. Other teams' services stay services of the base system, and agents' environments come later on the same ground. |
| C2 | What a person touches, since the main system has no terminal | Not the coordinator's lean ("the desktop's terminal opens straight into an environment"). No terminal of the desktop is assumed. A terminal is scoped to a dev environment and opens within it, or the terminal we ship knows about dev environments. Which of the two is open. |
| C3 | Docker's tools | Yes. Podman's per-user API socket is on, so `docker`, compose and editors' dev containers work against it unchanged. |
| C4 | The graphics card inside a container | Yes, Nvidia included, through the standard device description (CDI) that the image generates at start. Asked for per container, never given by default. |
| C5 | System-wide containers, or per person only | Per person only for now. Nothing of the system runs in a container. |
| C6 | Where images come from | Any registry a person names. A short name (`ubuntu`, `node`) resolves to Docker Hub. No trust list of ours for now. |
| C7 | Storage | Inside the person's folder, so it counts against that person's space with no rule of its own. Deleting the account deletes its images. |

## Options that were considered

Each lean was one of two or three ways:

- **C1:** dev environments first, or other teams' services first. Services already have a way to ship (an element of the base with its own user), so they do not wait on containers.
- **C3:** Podman's own command only, or its Docker-compatible socket too.
- **C4:** no graphics card in containers for now, or through CDI.
- **C5:** per person only, or system-wide containers as well.
- **C6:** any registry, or a list of trusted ones.
- **C7:** in the person's folder, or a store of its own outside it with its own accounting.

## Why

The reasons are the coordinator's, given with each lean; the owner took the leans without adding reasons of their own, except on C2.

- **C1.** It is the use the vision names, and the one with nothing else to stand on.
- **C3.** Every guide, compose file and editor extension assumes Docker's interface. The socket is also the clean answer for editors from Flathub that today ask to run commands on the host, which our permission ceiling refuses ([D190](D190-app-permissions-first-rulings.md)).
- **C4.** Machine-learning work is a main reason to want a dev environment on a machine with a graphics card. Asked for per container, so that no container has the card by default.
- **C5.** Nothing of the system needs it today, and a system-wide container store is a second place for privileged software to enter.
- **C6.** A short name that does not resolve as every guide expects reads as "containers are broken". A trust list is a policy we have no ground for yet.
- **C7.** One rule for a person's space, already built and measured ([D155](D155-folders-sized-to-set-aside-space.md)); a second store would need its own accounting and its own clean-up at account removal.
- **C2, the owner's remark.** The lean assumed a terminal that belongs to the desktop. The owner does not: the terminal is a thing of a dev environment, or a terminal that is aware of them. This agrees with [D502](D502-terminal-and-development-images.md), which makes Terminal a first-party app that opens into dev sandboxes and keeps a host shell for development images only.

## What it costs, and what is accepted

- **The API socket is the whole of a person's power.** Whoever can talk to it can start a container with any of the person's files mounted. So it is never given to a sandboxed app as it is: an app with the socket would be an app with no sandbox, which the owner ruled out ("no unauthorized programs can run unsandboxed", [D183](D183-an-apps-name-only-restricts.md)). This is why the owner's question below matters, and why C3's "answer for editors" is not finished by turning the socket on.
- **No trust list** means a person can run any image from anywhere, as on any developer's machine.
- **Images count against the person's space.** A few large images fill a folder; the space rule refuses writes when it is full, it does not hide the use.
- **Nothing of the system in a container** means a team that wants to ship a containerized service cannot, for now.

## Open

- **How a sandboxed app uses containers** (the owner's question: "could we allow flatpak apps to run their own podman containers (with similar sandbox at least) and manage only their own containers?"). Answered since by [D409](D409-apps-and-dev-environments.md).
- **Terminal scoped to an environment, or a terminal aware of environments**, and what an "environment" is as a thing a person sees (Q150).

## Detail

[specs/37-containers.md](../specs/37-containers.md) holds what is built and what is open.
