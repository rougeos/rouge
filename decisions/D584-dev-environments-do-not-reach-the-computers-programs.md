---
id: D584
title: A dev environment does not reach the programs of the computer, nor another environment
status: decided
date: 2027-01-02
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D454]
specs:
  - specs/43-dev-environments.md
---

# D584: What a dev environment may connect to

A program in a dev environment cannot connect to programs that run on the computer outside of it, and not to those of another environment. There is no setting that opens it. The other direction works as before: what a person starts inside, such as a website they are building, opens in the browser and in their apps. The internet and other computers at home can be reached.

**Status:** decided on 2027-01-02 by the owner, on task T2939. Tried in a virtual machine, not built. Until it is built, an environment shares the person's network, `localhost` included.

## The decision, in the owner's words

The owner chose the second of three options, "Always closed", and added:

> "I think we might open it to linked app later, but for now let's start closed."

On containers the owner had said on 2026-12-31:

> "Also, we still need networking features to work only between containers that share a same parent (would we enforce that through tags?)."

## Context

A dev environment is a separate Linux for a person's projects, with its own programs. It sees only the folders that the person gave it. [D454](D454-each-persons-apps-share-a-network-of-their-own.md) gives each person one network for all their apps. Environments are in it today, so a program in one can connect to every server that the person's apps and other environments run on `localhost`.

## Options considered

1. **Closed, and opened by the person for single programs,** by port number, in Settings. This was the recommendation: it is closed until somebody says otherwise, and a database or an AI model that runs outside stays usable.
2. **Always closed (chosen).**
3. **Open to every program on the computer,** as today.

## Why

The owner wants to start closed and may open it to linked apps later. The question had called this option the simplest and the safest. Nothing stored depends on the choice, so it can be widened at any time.

## How it holds

Each environment gets a network of its own, below the person's. It is closed by the way it is made and not by labels on containers. In the trial, 78 ways to reach a server outside were tried from inside, and none was answered.

## What it costs, and what is accepted

- A project cannot use a database, an AI model or another server that runs on the computer outside. It runs its own inside the environment.
- Two environments may both use the same port. The browser reaches the one that started first.
- One more small program runs for each running environment, 14 to 26 MB in the trial.

## Links

- [specs/43-dev-environments.md](../specs/43-dev-environments.md), section 2, "The network".
- [D457](D457-a-linked-app-opens-in-its-environment.md), what a link gives an app.
