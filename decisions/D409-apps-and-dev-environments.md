---
id: D409
title: An app is linked to a dev environment by being given that environment's own container engine
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D420, D432]
refines: [D400]
specs:
  - specs/37-containers.md
---

# D409: How an app with a window works with a dev environment

A person links an app, such as a code editor, to one of their dev environments. The app stays an ordinary sandboxed app with its window on the desktop, and it is given the container engine of that environment and of no other. An app that only wants containers of its own gets an engine of its own. Programs installed inside an environment that show a window on the desktop come later.

**Status:** decided on 2026-12-23 by the owner, answering task T475 (the first of four options). What it looks like to a person is still to be designed.

## Context

Development on Rouge happens in containers (D400). An editor is an app with a window, installed as a Flatpak in a sandbox. The owner asked on 2026-12-22 whether such an app could "run their own podman containers (with similar sandbox at least) and manage only their own containers", and on 2026-12-23 how that meets dev environments:

> I'm wondering if it's better to have VSCode be installed as a flatpak at the OS level and have podman access, or can I "link" it to a dev env (itself a container) and when VSCode runs it "sees" the environment from inside the dev env? Or just allow linking apps to dev envs and they can be launched inside or outside through different app icons or something. Explain what's possible. Also, I want to make sure that podman/docker will be usable even from within a dev env (itself a podman container).

Two facts shape the answer:

- An engine is Podman listening on a socket, which is a file. Whoever can open that file can give the engine any order, and an engine can mount any file it can read. The person's own engine reads all of the person's files, so an app that is given it has no sandbox left.
- An engine can be started so that it sees only some folders. Everything it runs is then held to those folders, whatever is asked of it.

## The options

1. Link an app to an environment as the main way, an engine per app beside it, and programs inside an environment later.
2. The same, and programs inside an environment shown on the desktop now.
3. Only an engine per app, with no linking.
4. Sandboxed apps get no containers.

## Why

The owner took the first, as recommended, and asked how an environment's engine is handed to an app. The explanation is the next section. No further reason was given. The reasons given with the recommendation were:

- It is how editors already work with containers: the window stays outside, and the terminal, the language tools and the debugger run inside.
- The app reaches the environment's folders and nothing more of the person's.
- Programs inside an environment need work in the compositor first: a connection for each environment that is treated as untrusted, the graphics card, and fonts.

## How it works

- Each environment has an engine of its own, which sees only the folders the person gave that environment. So it has a socket of its own.
- To link an app, a helper of the base puts that one socket in the private folder that only this app sees, and the app is started with the setting that says which engine to use (`DOCKER_HOST`).
- One install of the app serves every link. "Editor" opens it with no environment, and "Editor, work" opens the same app linked to the environment named work.
- An app that wants only its own containers gets an engine of its own in the same way. That engine sees what the app may read.
- Podman and Docker inside an environment use the environment's own engine, handed inside it. A second engine nested in the container is an option and not the default.

## What was tried

On our image, with VS Code from Flathub under our permission rules:

- An engine per app: 28 checks that a container reaches no file outside the app's view and 21 that two engines are separate, all passing. It starts in under 0.2 seconds and takes about 39 MB while idle. This ran in a virtual machine on aarch64.
- An environment's socket placed in the editor's folder: from inside the editor's sandbox a standard Docker client listed the environment's containers and entered them. It reached the environment's folders, and not the ones the editor itself may read. Tried once, in the same machine.
- Docker's own client inside a container, against the engine outside it: works, on an x86_64 PC. That engine was the test account's own, not an environment's.

Not tried: the editor's dev-container extension in its own window (the command-line tool of the same specification was used), a graphics card, a second editor, and an icon for each link.

## What it costs, and what is accepted

- An app with an engine reaches more of the kernel than an ordinary sandboxed app: it can make namespaces, mount inside them and trace processes in its containers. So it is a permission the person sees and gives, never a default.
- The app needs a Docker client inside its sandbox. The editor that was tried has none.
- An app that cannot work inside a container gains nothing from a link. It opens the environment's folder like any other.

## Still open

- One app open on two environments at once. The setting is given when the app starts, so a second link needs a second running copy, or the app's own way to choose.
- Taking a link away. Removing the socket stops new connections; one that is already open stays open until it is ended.
- What a person sees: how a link is made, and how a window shows which environment it belongs to.

## Links

- [specs/37-containers.md](../specs/37-containers.md), what the base provides.
- [D400](D400-containers-first-choices.md), the first choices, and [D190](D190-app-permissions-first-rulings.md), the permissions of apps.
- Task T475, and T826 for the design.
