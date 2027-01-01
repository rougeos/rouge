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
| Apps and environments | A person links an app to an environment, and the app gets that environment's own engine and no other. An app that wants only its own containers gets an engine of its own. Both are a permission the person gives. Programs inside an environment with a window on the desktop come later. | [D409](../decisions/D409-apps-and-dev-environments.md) |
| Dev mode | Environments live in Settings and are hidden until an administrator turns on dev mode. An account's first environment is then made by itself. | [D420](../decisions/D420-dev-mode-and-host-commands.md) |
| Host commands | An app that asks to run a command "on the host" gets no answer on Rouge. Linked to an environment, its command runs inside that environment's container. | D420 |
| Making a link | Only the person makes one. It is offered when such an app is installed, and when an app first tries to run a host command without a link. No app is linked by itself. | [D432](../decisions/D432-a-person-links-an-app-and-a-server-in-each-environment.md) |
| The first command | With dev mode on, an app that asks to run a command on the computer is heard by a service of ours that runs nothing; the desktop then asks whether to link it. | [D457](../decisions/D457-a-linked-app-opens-in-its-environment.md) |
| A linked app | Its own icon opens it in the environment linked first. It shares that environment, the terminals in it included, and the question before the link says so. | D457 |
| Whose dev mode | One account's. Each administrator turns it on for themselves. | D432 |
| Several environments in one terminal | Each environment runs a server by default. Our terminal app comes with dev mode, shows every environment of the account by itself and can add remote ones. Whether the server also speaks the Rex protocol is open. | D432, D420, Q150 |
| A terminal | No terminal of the desktop is assumed. A terminal is scoped to a dev environment and opens within it, or the terminal we ship knows about environments. | D400, C2; [D502](../decisions/D502-terminal-and-development-images.md) |

**x86 containers on Apple Silicon (D580, owner, 2027-01-01).** They are to run in a small hidden machine with 4 KiB pages that the system starts for them, the same one that x86 games use. A direction: nothing is built, and until then a Mac runs ARM containers alone ([D301](../decisions/D301-apple-silicon-x86-containers-deferred.md)). See [D580](../decisions/D580-one-small-machine-for-x86-programs-on-apple-silicon.md) and task T3112.

## Built, and how it is tested

- The subordinate IDs, the sign-out and storage in the folder: part CT of the accounts tests, nine groups, in every build (run, a build with several users inside, ranges that never overlap, storage inside the folder only, the same ranges after a restart).
- Seen on the lab desktop from `main`'s published image: a signed-in account pulls and runs a public image rootless.

Already on in the image, read on the lab desktop on 2026-12-22: each person's API socket (C3), through the per-user preset (`os/files/presets/10-rouge-user.preset`). It is on demand: nothing runs until a program connects.

Root's API socket (`/run/podman/podman.sock`) is not turned on: the first list of presets enabled it, marked unsure, and D400 has containers per person only, so the line was removed on 2026-12-22.

### The graphics card (C4, T1562)

A container gets the card only when it asks: `podman run --device system/gpu=all …`. `rouge-gpu-cdi.service`, which udev starts over whenever a node of a card comes or goes, writes the descriptions (CDI) to `/run/cdi` from the cards there are, also once at each start of the machine; a run that fails is tried again, and so is one that finds a card named by Nvidia's driver without its node, for a minute.

| Name | What it hands over |
| --- | --- |
| `system/gpu=all` | Every card of the computer. Only `all`: a number would mean another card on another day. |
| `nvidia.com/gpu=all`, `=0`, `=1` … | Nvidia's cards under Nvidia's driver: the device nodes and, read-only, the driver's files. |
| `amd.com/gpu=all`, `=0` … | AMD's cards and `/dev/kfd`. |
| `intel.com/gpu=all`, `=0` … | Intel's cards. |

- **Open drivers** (AMD, Intel, a virtual machine's card, `nouveau`): the render node, and `/dev/kfd` for AMD. The container brings Mesa or ROCm. No node that can set the screen is handed over: no `card*` node, Nvidia's modeset node included. `/dev/kfd` is one node for every AMD card, so `amd.com/gpu=0` also computes on the others. On a computer with Nvidia's card and another, `system/gpu=all` brings both, and the other card needs the container's own Mesa.
- **Nvidia:** the nodes, the libraries for computing (CUDA), drawing (EGL, OpenGL ES, Vulkan) and video (NVDEC, NVENC), and `nvidia-smi`. `libcuda.so` is there without its number too, since programs load it by that name. Not `nvidia-uvm-tools` (profilers), OpenCL, OptiX, DLSS or the CUDA debugger. The container brings the loaders (`libvulkan1`, `libegl1`), and Vulkan also needs `libx11-6` and `libxext6` in it.
- **No hook runs and no `ldconfig`:** each library is mounted under the name programs load, in Debian's folder and in Fedora's. So `ldconfig -p` in the container does not list them, and a container with a newer CUDA than the driver does not switch to its forward-compatibility libraries by itself. Alpine gets the devices, but Nvidia's libraries need glibc.
- **Numbers** follow the PCI bus, as `nvidia-smi` numbers cards. CUDA's own default order is fastest first: set `CUDA_DEVICE_ORDER=PCI_BUS_ID` where a program's numbers must match. A container given `=1` alone calls that card 0.
- **A container that is kept** holds an empty file of its own for each file mounted where its image had none. An image made from it with `podman commit` has those empty files, and without the card programs there fail with "file too short".
- **Asking for the card gives reading and writing of the card itself**, with all that its driver offers a program.
- **A number picks a card; it is no wall between cards.** Nvidia's control nodes and `/dev/kfd` are one for all of them.
- **The files mounted in cover the container's own of the same name**, also with `system/gpu=all` on a computer with another card too.
- **What it grants:** nothing that the account could not open already. Render nodes, `kfd` and Nvidia's nodes are 0666 on the machine; the description only brings them into the container.
- **Docker's ways of asking**, through the API socket: `--device nvidia.com/gpu=all`, and in compose `devices:` with that name or `driver: cdi` with `device_ids:`, work. **`docker run --gpus all` and compose's `driver: nvidia` are ignored without a word** by Podman 6.2.1, whose compatibility API honours only `cdi`. Podman's own `podman run --gpus all` works with Nvidia's and AMD's cards, not with Intel's or a virtual one.
- **Tested:** the program over made-up trees in every build (`os/tests/gpu-cdi.py`); in the VM, CT11 (a container that asks opens the node, one that does not has none; it does not draw); on the test PC with a real card, `lab/gpu-container.sh`.

### What a container reaches of the kernel (T513)

- The kernel's log: only root's programs read it (`kernel.dmesg_restrict=1`), so a container does not, `--privileged` included. An administrator uses `journalctl -k` or `sudo dmesg`. Tested: CT10, KR1.
- Modules: opening a socket loads no module of a kind that nothing in the image uses (`os/files/hardening/60-rouge-no-autoload.conf`), for any program. A Bluetooth adapter brings RFCOMM, BNEP and HIDP with it. Tested: KR1, F22, CT10, BT1.
- Keyring calls: left as Podman's default profile has them, which allows `keyctl` and refuses `add_key` and `request_key` (Docker's refuses all three). Each container gets a session keyring of its own and its user namespace its own user keyring; `/proc/keys` is masked; the contents of the person's keys cannot be read from a container, and the image keeps no key of a person's in the kernel. Closing `keyctl` would take a copy of the profile of our own, to be kept current with every Podman, for little. Measured with keys made for it, on the aarch64 image in a virtual machine: a container could not read them, as its root or as another user.

## Open

### The API socket and sandboxed apps

The socket is the whole of a person's power: whoever can talk to it can start a container with any of the person's files mounted. An app that is given the socket as it is has no sandbox left, which the owner has ruled out ([D183](../decisions/D183-an-apps-name-only-restricts.md)). So the socket is for the person's own unsandboxed tools, and an app from Flathub is never given it by the permission ceiling ([D190](../decisions/D190-app-permissions-first-rulings.md)).

The owner's question (2026-12-22): "Something like VSCode: could we allow flatpak apps to run their own podman containers (with similar sandbox at least) and manage only their own containers?"

The way that was tried (T475, 2026-12-22, on `main`'s image in an aarch64 VM, with one editor from Flathub):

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

Not tried: x86_64, a graphics card inside such a container, a second editor.

**Decided since** ([D409](../decisions/D409-apps-and-dev-environments.md), 2026-12-23): an app is linked to an environment by being given that environment's engine; an engine per app stands beside it. Until the helper is built, no sandboxed app is given any socket of Podman's.

**Designed on 2026-12-27, and the owner's three answers on 2026-12-28 ([D457](../decisions/D457-a-linked-app-opens-in-its-environment.md))**. The design (T826) had to settle, with the apps coordinator:

- One helper of the base that starts an engine per environment and per app, and places its socket.
- Host commands (D420): what answers an app's request in Flatpak's place, how it knows which app is asking, and that it can reach the environment and never the host.
- One app open on two environments at once. `DOCKER_HOST` is read when the app starts, so the second link needs a second running copy or the app's own way to choose. An app that cannot do either says so to the person; it never moves an open window to another environment.
- Taking a link away: removing the socket stops new connections only. Whether the open ones are ended at once is said to the person.
- A link follows the environment's identifier, not its name, so it survives a rename and a restart.
- What the person sees: where a link is made, the entry it adds to the apps menu, and how a window and a terminal show which environment they belong to.

### What an environment is to a person

Decided on 2026-12-26 (D420): with dev mode on, an account has a first environment without setting anything up, and a person adds more in Settings. Dev mode is turned on for one account (D432). Open: what else it covers, and whether the server in each environment speaks the Rex protocol (Q150).
