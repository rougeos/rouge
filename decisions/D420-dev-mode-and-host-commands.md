---
id: D420
title: Dev environments appear once an administrator turns on dev mode, and a linked app's host commands run inside the environment
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D432, D585]
refines: [D409, D400, D152]
specs:
  - specs/37-containers.md
---

# D420: Dev mode, and what a linked app may do

Dev environments live in Settings, and are hidden until dev mode is turned on, which only administrators can do. When an app is linked to an environment, the commands it asks to run "on the host" run inside that environment's container. With dev mode on, an account has a first environment without setting anything up. Each environment is meant to offer a server that speaks the Rex protocol, so that one terminal can reach several environments.

**Status:** decided on 2026-12-26 by the owner, answering task T826 point by point. Not built.

## Context

D409 settled that an app such as a code editor stays in its sandbox and is linked to a dev environment. Four things were left for the person's side of it: where environments live, which apps can be linked, what the person reads before linking, and whether every account starts with an environment.

Some apps on Linux are made to leave their sandbox: they ask the system to run a command outside it, "on the host". Code editors use it for their terminal and their tools. On Rouge no app may do that, because nothing runs outside a sandbox but the system's own programs (D413).

## The owner's answer

On where environments live:

> We can start by having it in settings. We'll see how that feels and whether a dedicated app is needed. Not visible by default: need to enable "dev mode" first. Only for admins.

On which apps can be linked, and what a link gives:

> I think part of the thing is going to allow apps to call "host" commands (which they can't in normal Rouge), but when linked to a dev env, host commands will go to the container. It's how apps can interface with docker, terminal commands, and so on.

On what a person reads before a link is made ("Editor can read and change everything in work: its folders (Projects/site) and what runs there."):

> Sure.

On whether every account starts with one environment:

> Yes, but only after enabling dev mode. And I think we'll have by default a rex-protocol server that exposes the environment to rex clients, making it possible to have a single terminal that can access multiple environments (without needing to start a terminal per env).

## The options

1. For the place: a page for each environment in Settings (chosen, to begin with), or an app of its own.
2. For the apps: only those known to work with containers, by their package's word or a list of ours (the recommendation), or any app. The owner answered with what a link should do instead of with one of the two.
3. For the first environment: made when it is first needed (chosen, with dev mode on), or always made by the person.

## Why

The reasons in the owner's words are the ones above: host commands are how apps work with Docker and with a terminal, and one terminal should reach several environments. No reason was given for dev mode or for its limit to administrators.

## What follows, as the coordinator reads it

These are readings and not the owner's words. They are shown with the design before anything is built.

- **Which apps can be linked** can then be read from the app itself: one that asks to run host commands, or to use a container engine, gains from a link. No list of ours is needed.
- **An app that is not linked still has no host commands.** Nothing about dev mode lets a program run outside a sandbox: D413 stands.
- **The environment's own engine stays** (D409). An app that speaks to Docker directly is given it, and one that runs the `docker` command finds it inside the environment.
- **An account that is not an administrator's has no dev environments** for now.

## What it costs, and what is open

- The way apps ask for host commands is Flatpak's own, and its answer is made for the real host. Ours has to answer in its place, know for certain which app is asking, and never reach the host.
- What dev mode covers besides environments, and whether it is a choice for each account or for the computer.
- The Rex server: which program, who may connect to it, and what a session keeps when a window closes (Q150).

## Links

- [specs/37-containers.md](../specs/37-containers.md)
- [D409](D409-apps-and-dev-environments.md), how an app is linked; [D400](D400-containers-first-choices.md), containers; [D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md); [D152](D152-built-in-multiplexing-terminal.md) and [D502](D502-terminal-and-development-images.md), the terminal.
