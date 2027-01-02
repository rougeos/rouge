---
id: D457
title: A linked app opens in its environment and shares it, and its first command brings the question
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D585]
refines: [D432, D190]
specs:
  - specs/37-containers.md
---

# D457: What an app does before and after it is linked to a dev environment

Three rules for apps such as an editor, on an account that has turned on dev mode:

1. **An app that asks to run a command on the computer is heard by a service of ours, which runs nothing.** It answers that the app is not linked to an environment, and the desktop asks the person whether to link it. Only an app whose package says that it runs such commands can ask, and only on an account with dev mode.
2. **Once linked, the app's own icon opens it in the environment that the person linked first.** With a second environment there is an entry for each, and one to open it in the person's own home.
3. **A linked app shares the whole environment,** the person's terminals in it included: what it runs there could read them and type into them. The question before the link says so.

**Status:** decided on 2026-12-28 by the owner, answering task T826 with the first option, "All three as recommended". Nothing of it is built. With the answer came a question on the third rule, answered in the same task (below).

## Context

A dev environment is a container with some of the person's folders. An app stays in its sandbox and is linked to an environment only by the person ([D432](D432-a-person-links-an-app-and-a-server-in-each-environment.md)), at its install or when it first tries to run a command outside its sandbox.

- Such a command is a message to a program outside the sandbox. Until now every app's message of that kind was thrown away before any program heard of it, so nothing could ask the person.
- What the icon opens had been left open in D432.
- The terminal sessions of an environment run inside its container, so that nothing on the system has to read what a session prints. A linked app's commands run in the same container, as the same user.

## The owner's answer

> option 1: All three as recommended; I don't fully understand what "see your terminals in that environment mean"... What does it "see"? What API does it use?

The coordinator's reply, in short: there is no interface for it, and an app is shown nothing. Programs of one user in one container can reach each other, as any program on a Mac can ask `tmux` for a session's text or send keys to it. The system does not offer it, and builds no wall inside the environment. Terminals of other environments, other apps and the screen are out of reach.

## Options considered

1. For the first command: let the message through to a service that runs nothing (chosen), or offer the link only at install and in Settings.
2. For the icon: the environment linked first (chosen), or the person's own home, with a separate entry for the environment.
3. For the terminals: shared with what runs in the environment (chosen), or a session server of ours outside the container, which keeps them apart.

## Why

- The first is what makes the question at the first command possible, which the owner had asked for in D432.
- The second: an editor that opens without its environment has no terminal and no tools, and the person would look for the other entry each time.
- The third: a linked app can already change every file and program in the environment, the ones that a shell starts included. A wall around the terminals would need a larger program outside the container, which reads what untrusted programs print, and would protect little.

These are the reasons given with the recommendation. The owner gave none of their own.

## What it costs

- A password typed into a terminal of an environment can be read by a bad extension of an app linked to it. Work that must not know of each other goes into two environments.
- The service has to hold the name that such messages go to, in place of Flatpak's own helper, which would run them on the real system. Every build checks who holds it.

## Links

- [specs/37-containers.md](../specs/37-containers.md)
- [D432](D432-a-person-links-an-app-and-a-server-in-each-environment.md), who makes a link; [D420](D420-dev-mode-and-host-commands.md), host commands; [D190](D190-app-permissions-first-rulings.md), the first rulings on permissions; [D413](D413-nothing-runs-outside-the-sandbox-but-our-own.md), no program outside the sandbox.
