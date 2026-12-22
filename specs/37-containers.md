# 37. Containers

**Status: brick 7 of [os-plan.md](os-plan.md), task T215. The first choices are the owner's ([D400](../decisions/D400-containers-first-choices.md), 2026-12-22). The ground is built and tested in every build; the parts a person or an app touches are open.**

Containers are how development happens on Rouge: the vision's sixth pillar puts every dev environment in a container and no terminal on the main system. This spec says what the base provides for that, and what is not settled.

## Decided

| | | From |
| --- | --- | --- |
| The engine | Rootless Podman, as each person. In the image: Podman with crun, conmon, netavark, pasta and fuse-overlayfs. | T215 |
| Who they are for first | Dev environments. Other teams' services stay services of the base (brick 5); agents' environments come later on the same ground. | D400, C1 |
| Subordinate IDs | Every account has its own 65,536 user and group IDs from a fixed rule on its ID, written at each start, stored nowhere. 1,023 accounts on a machine. | [D198](../decisions/D198-subordinate-ids-from-a-fixed-rule.md) |
| Docker's tools | Podman's per-user API socket is on, so `docker`, compose and editors' dev containers work against it unchanged. | D400, C3 |
| The graphics card | A container may be given the card, Nvidia included, through a device description (CDI) generated at start. Asked for per container, never by default. | D400, C4 |
| Scope | Per person only. Nothing of the system runs in a container. | D400, C5 |
| Images | From any registry a person names. A short name resolves to Docker Hub. No trust list of ours. | D400, C6 |
| Storage | Inside the person's folder (`config/xdg/data/containers`), counted against that person's space by the one rule of [spec 31](31-folders-and-free-space.md). Removing the account removes its images. | D400, C7 |
| Sign-out | A sign-out ends the person's containers and waits for them before the folder is closed. | T215, [spec 26](26-account-service.md) |
| A terminal | No terminal of the desktop is assumed. A terminal is scoped to a dev environment and opens within it, or the terminal we ship knows about environments. | D400, C2; [D502](../decisions/D502-terminal-and-development-images.md) |

## Built, and how it is tested

- The subordinate IDs, the sign-out and storage in the folder: part CT of the accounts tests, nine groups, in every build (run, a build with several users inside, ranges that never overlap, storage inside the folder only, the same ranges after a restart).
- Seen on the lab desktop from `main`'s published image: a signed-in account pulls and runs a public image rootless.

Already on in the image, read on the lab desktop on 2026-12-22: each person's API socket (C3), through the per-user preset (`os/files/presets/10-rouge-user.preset`). It is on demand: nothing runs until a program connects.

To correct: the image also turns on root's API socket (`/run/podman/podman.sock`, root only), from the first list of presets, where it was marked unsure. D400 has containers per person only, so it is removed with the next change to the image.

Not built yet, of what is decided: the graphics card's device description (C4).

## Open

### The API socket and sandboxed apps (Q181)

The socket is the whole of a person's power: whoever can talk to it can start a container with any of the person's files mounted. An app that is given the socket as it is has no sandbox left, which the owner has ruled out ([D183](../decisions/D183-an-apps-name-only-restricts.md)). So the socket is for the person's own unsandboxed tools, and an app from Flathub is never given it by the permission ceiling ([D190](../decisions/D190-app-permissions-first-rulings.md)).

The owner's question (2026-12-22): "Something like VSCode: could we allow flatpak apps to run their own podman containers (with similar sandbox at least) and manage only their own containers?"

The way that was tried (T475, 2026-12-22, on `main`'s image in an x86_64 VM, with one editor from Flathub):

- **An instance of the engine per app.** The app talks to a Podman service that is its own: its own image and container store under the app's data folder, its own socket placed where only that app's sandbox sees it. It then lists, starts and removes its own containers and no one else's.
- **That instance runs in the app's own view of the files.** It is started by a helper of the base inside a mount namespace built like the app's sandbox, so a container it starts can mount only what the app itself could already read. The limit is then not a filter on requests, which could be got around, but what exists in that view.

**What the trial showed.** It works.

- The editor's dev-container extension builds, starts, restarts and enters a container through the app's own socket, with no permission beyond the one that gives it the socket. It needs a docker client inside the app.
- 28 checks that a container cannot reach a file outside the app's view, and 21 that two apps' instances are separate, pass. A container started with every flag that asks for the host (privileged, the host's process, network, IPC and user namespaces, no system-call filter) still sees only the app's view.
- An instance starts in 0.12 to 0.18 s, on demand through its socket; it takes about 39 MB while idle and ends by itself when no container runs.
- Lending one of the person's environments to an app works the same way: the app saw the environment's containers, and an app it was not lent to did not.
- A fault of the first version was found and fixed: the instance's runtime state outlived it, so a restarted instance could not start a container it had before. The helper clears that state at each start.

**What it costs.**

- Such an app reaches more of the kernel than an ordinary sandboxed app: it creates user namespaces, mounts inside them and traces processes in its containers. So it is a permission the person sees and grants, under the ceiling, never a default.
- To build: a helper of the base that starts the instances, a line in the permission ceiling, activation by socket per app, the removal of a store owned by subordinate ids, and a range of ids per app, which touches the layout of [D198](../decisions/D198-subordinate-ids-from-a-fixed-rule.md).

Not tried: aarch64, a graphics card inside such a container, a second editor.

**Not decided.** Whether it is offered, and whether it is built alone or together with dev environments, is with the owner (T475). Until then no sandboxed app is given any socket of Podman's.
- **What "similar" cannot mean.** A container needs more of the kernel than Flatpak's filter lets an app use (namespaces of its own, mounts inside them). So an app with this permission reaches more of the kernel than an app without. It is a permission like any other: asked for, capped by the ceiling, shown to the person.

What the trial must answer: whether Podman runs so (storage, network through pasta, a build) inside such a view; what it costs to start; what an editor's dev-container extension needs beyond the socket; and whether one of the person's dev environments can be lent to an app the same way (an instance per environment, granted to an app by the person), which would make "environment" the one thing a terminal and an editor both open.

### What an environment is to a person

A default environment for each account, made when first needed, and more that a person adds: proposed in T215's question, not decided. It depends on the terminal's form (Q150) and on the answer above.
