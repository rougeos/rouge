---
id: D152
title: A built-in multiplexing terminal, in the manner of Rex
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D502, D420, D432, D483]
refines: []
specs:
  - specs/00-vision.md
---

# D152: A built-in multiplexing terminal

Rouge has a terminal built in that multiplexes sessions, in the manner of Rex. It is to be designed when the developer experience is worked on, together with dev sandboxes.

**Status:** decided on 2026-12-15 by the owner, as a goal, with its timing: later, with the developer experience. Not designed or built ([Q150](../specs/open-questions.md)).

## The decision, in the owner's words

> "To add to the goals: a built-in multiplexer terminal like Rex. But we'll get there when we work on the dev experience (dev sandboxes, and so on)."

## Refined on 2026-12-22

The owner added a terminal to the list of first-party apps (as relayed by the apps coordinator, whose task T458 holds the words; the record is D502, in the apps' range):

> "Let's add to the list of apps: A terminal. Probably using libghostty or something like that. Will only be in dev images for the system terminal, and will be part of the dev experience when we figure that out. Dev experience might support a multiplexer like Rex out of the box, since I believe the protocol is open."

What this changes in this record:

- **Two terminals, told apart by the image.** A terminal onto the system itself exists in development images only. The product has none: its Terminal is part of the developer experience and opens into dev sandboxes, as the sixth pillar says. The orchestrator's reading in "Context" below is now the owner's stated boundary for the system terminal.
- **The multiplexer is a possibility, not a requirement.** "Might support a multiplexer like Rex out of the box" replaces this record's firmer "like Rex". Which multiplexer, and whether one ships, stays open (Q150).
- **The emulator has a candidate, not a choice:** libghostty "or something like that".
- **The app is the apps coordinator's;** what it needs from the base (a way into a dev sandbox, sessions that outlive a window) comes as tasks in area `os`.

## Context

Rex is the terminal multiplexer already used in this project to reach a remote test machine. As used here, it keeps named sessions that outlive the window that shows them, reaches several hosts, and runs each command as a block whose output can be read back afterwards, by a person or by an agent.

The sixth pillar of the vision says that all development environments are containers and that there is no terminal with access to the main system. A built-in terminal therefore opens into dev sandboxes, not onto the host. That reading is the orchestrator's; the owner's message ties the terminal to "dev sandboxes" without spelling it out.

## Options considered, and why

The owner stated this as a goal and gave no reason with it. No options were compared.

## What it costs, and what is not known

The orchestrator's observations.

- **What "like Rex" covers** is not listed: sessions that persist, several hosts, command blocks, an interface for agents. To confirm with the owner when the work starts.
- **It is a first-party app,** so it is built on our app framework and needs a terminal emulator inside it (text rendering, escape sequences, input methods), which the framework does not have.
- **Sessions that outlive the window need a background service,** which has to respect the rules on what runs before sign-in and during sleep.
- **Agents.** A terminal whose commands and outputs are structured is also how an agent works in a sandbox; the terminal and the agent manager (the seventh pillar) may share that layer.

## Relation to other decisions

- Pillars 6 and 7 of the vision.
- Q151: remote access between machines (Tailscale and similar), which the owner raised in the same message as a probable need, not a decision.

## Where the detail lives

- [specs/00-vision.md](../specs/00-vision.md). Open: [Q150](../specs/open-questions.md).
