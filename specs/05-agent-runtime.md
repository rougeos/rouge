# 05. Agent runtime: environments, isolation, safeguards

Status: **Partly decided; parked.** Agent work starts much later (D38); until then this spec is kept as the record and is not developed further. Decided: btrfs inside each user's folder, on which snapshots and undo rest (D36); agent work made safe, with continuous snapshots as one means (D37); agents work on the user's live files with snapshots and undo, the overlay variant deferred (D38, Q103); history covers `files`, `apps` and `config` (D39), with the schedule and retention proposed in [09-agent-safety-snapshots.md](09-agent-safety-snapshots.md) (Q100); what agents reach by default (D23: the user's `user` folder, not `config` or `apps` except by specific permission), the harnesses (D6), the agent-first desktop and invisible agent desktops (D4, D5), GPU-first rendering with a CPU fallback (D40), multi-user with per-user encrypted folders (D22, D28), and the from-source base (D18). Everything else here is a proposal awaiting the owner: isolation strength (Q20), network default (Q21), credentials (Q22), the Antigravity GUI (Q23), how agents use Flatpak apps (Q29), agents after a reboot (Q49), and agent-desktop rendering without a GPU (Q61, Q62). Container images are stored per user (D34); sharing them between users is a later question (Q58). See [open-questions.md](open-questions.md). [04-state-model.md](04-state-model.md) is the reference for the folder layout, encryption and access rules; the compositor side of agent desktops is in [02-desktop-environment.md](02-desktop-environment.md). Written 2026-12-10, revised the same day for D18 to D36.

## Summary

**Decided (D23).** An agent reaches the user's `~/files` folder by default. It does not reach `~/config` or `~/apps`, unless the user grants a specific permission.

**Recommendation.**

1. **Runtime: rootless containers (Podman with crun), driven by a small system service, the "environment daemon" (envd).** Each agent gets its own user namespace, network namespace and cgroup. The agent's desktop runs *inside* the container: a headless instance of our own compositor, on the GPU when there is one and on the CPU otherwise (D40), with frames exported to the agent manager. The agent's GUI apps, Flatpaks included, run inside the container and never connect to the user's compositor (section 2, and the Q29 proposal). Nested containers work through Podman-in-Podman. freedesktop-sdk provides Podman, crun, passt and fuse-overlayfs ([07](07-from-source-base.md) section 11).
2. **Default posture: "the user's files, with undo, and walls around secrets and the network".**
   - **Read-write to `~/files`**, mounted at the same absolute path. Nothing else from the user's folder.
   - **An automatic snapshot** of `~/files` when each agent task starts and ends, plus periodic snapshots, kept inside the user's own encrypted filesystem, and a per-agent record of which files it changed. This gives per-file undo. It is the same mechanism that limits app damage under D26 ([03](03-app-model.md) section 5). Schedule and retention are proposed in [09](09-agent-safety-snapshots.md) (Q100).
   - **Network egress through a per-agent proxy** with an allowlist: the agent's model provider, package registries and git hosts by default. Anything else needs approval (Q21).
   - **Harness credentials held by the agent manager** in the user's encrypted folder and given to each environment separately (Q22).
   - **Hardening:** rootless, no new privileges, the default seccomp profile, Landlock where useful. There is no SELinux by default (D18).
   - **A complete audit log** of commands, file changes and network requests.
3. **Where agent state lives.** Environment homes, harness credentials, policies and container images live under the agent manager's app folder, `~/apps/<agent-manager>/`, inside the user's encrypted folder. Agents run only while their user is signed in or locked (section 2, lifecycle).
4. **What the user can change.** Loosen: open network, a shared credential, specific permissions on `~/apps/<id>` or `~/config` areas (D23), no snapshots for a bulk folder. Tighten: read-only `~/files` with reviewed "proposed changes" (review mode: an overlay here, a writable snapshot per task in [09](09-agent-safety-snapshots.md) section 2.2; the overlay idea is deferred, Q103), folder-scoped access, a stronger runtime (gVisor). Per agent or per project.
5. **One foundation for agents and human dev environments (pillar 6).** Same daemon, images and mounts. They differ in where the desktop shows, in network and snapshot defaults, and in who approves actions. devcontainer.json is accepted as an input. Toolbx and Distrobox are a UX reference, not a security model.

**What would change the recommendation.**

- If the owner wants protection against a kernel exploit from an agent, containers are not enough (Q20). The answer is gVisor (a user-space kernel; compatibility costs) or microVMs. Docker's agent sandboxes chose microVMs for this reason ([Docker: Why MicroVMs](https://www.docker.com/blog/why-microvms-the-architecture-behind-docker-sandboxes/)). The vision says "not a VM" about the desktop.

Snapshot-based undo rests on btrfs inside each user's folder, which is decided (D36).

## Terms used

- **Harness:** the agent program itself (Claude Code, Codex, Antigravity). It calls a hosted model and runs tools on the machine.
- **Environment:** the container an agent (or a person) works in: a root filesystem image, mounts, network policy, resource limits and a desktop.
- **Rootless container:** a container started without root, in which "root" is mapped to an unprivileged range of user IDs (a *user namespace*).
- **seccomp:** a kernel filter on which system calls a process may make.
- **Landlock:** a Linux security module that lets an unprivileged process restrict its own file and network access. TCP rules arrived in Landlock ABI 4, scoping of signals and abstract Unix sockets in ABI 6, audit logging in ABI 7, and UDP rules in ABI 10 ([kernel docs](https://docs.kernel.org/7.2/userspace-api/landlock.html)). We build the kernel (D18), so its Landlock support is our configuration choice.
- **Egress allowlist:** a list of network destinations a process may reach. Everything else is blocked.
- **Prompt injection:** text in a file, web page, issue or tool output that the model treats as instructions.
- **Software rendering:** drawing frames on the CPU (pixman, llvmpipe, lavapipe) without a GPU.

## 1. The three harnesses today

| | Claude Code | Codex | Antigravity |
| --- | --- | --- | --- |
| Forms | CLI (`claude`), IDE extensions, Agent SDK; also the Claude desktop app (Linux beta since 30 June 2026, Ubuntu and Debian, with Chat, Cowork and Code; computer use not available on Linux) ([changelog](https://claude.com/changelog/claude-desktop-linux-beta)) | CLI (`codex`), IDE extension; the Codex desktop app ships inside the ChatGPT desktop app for Linux, a preview since 11 August 2026 for Ubuntu 24.04/26.04 and Debian 13, without computer use ([OpenAI community announcement](https://community.openai.com/t/codex-in-chatgpt-desktop-app-for-linux-is-now-in-preview/1390027); [TechRepublic](https://www.techrepublic.com/article/news-openai-chatgpt-codex-linux-desktop-preview/)) | **Three products now.** The Antigravity App (2.0, a standalone agent-first desktop app, no editor, launched 19 May 2026); the older Antigravity IDE (VS Code-derived, still available); and the Antigravity CLI (`agy`), plus an SDK ([Antigravity 2.0 announcement](https://www.antigravity.google/blog/introducing-google-antigravity-2); [changelog](https://antigravity.google/changelog.md)) |
| Linux support | Native | CLI native; app in preview | App v2.39.0 (8 Dec 2026) and IDE v2.10.0 as `.tar.gz` for x64 and ARM64, glibc ≥ 2.28; CLI v1.5.16 via `curl … install.sh` ([download page](https://antigravity.google/download?os=linux)). No official .deb/.rpm for 2.x per user reports ([forum](https://discuss.ai.google.dev/t/antigravity-2-x-no-fedora-linux-sem-rpm-oficial/167608/2), unverified). The app can also drive a remote Linux machine over SSH (v2.33.0) |
| Headless | `claude -p` (print mode), JSON and stream-JSON output; Agent SDK | `codex exec` | `agy -p` with `--output-format text\|json\|stream-json`, `--continue`, `--conversation <id>`; unapproved actions are "soft-denied" in headless runs ([headless docs](https://antigravity.google/docs/cli/headless.md)) |
| Auth | claude.ai subscription (browser OAuth), Console API key, Bedrock, Google Cloud, Foundry, gateway. Long-lived token for headless use via `claude setup-token` → `CLAUDE_CODE_OAUTH_TOKEN` ([auth docs](https://code.claude.com/docs/en/authentication)) | ChatGPT login (browser or device code `codex login --device-auth`) or API key (`codex login --with-api-key`) ([auth docs](https://learn.chatgpt.com/docs/auth)) | Google sign-in (OAuth; for SSH sessions a paste-back code), Gemini API key (`modelProvider: gemini` plus `GEMINI_API_KEY`), or Google Cloud ADC with `AGY_ADC_AUTH=true` ([install & auth docs](https://antigravity.google/docs/cli/install)) |
| Where credentials live on Linux | `~/.claude/.credentials.json` (mode 0600); `CLAUDE_CONFIG_DIR` relocates it | `~/.codex/auth.json` (plaintext) or OS keyring; `cli_auth_credentials_store = file\|keyring\|auto\|ephemeral` | OS keyring via Secret Service/D-Bus; settings in `~/.gemini/antigravity-cli/settings.json` |
| Built-in sandbox on Linux | bubblewrap for filesystem isolation, plus a network namespace with a host-side proxy enforcing a domain allowlist (empty by default); optional seccomp filter for Unix sockets. Writes limited to the working dir; reads allowed broadly except credential dirs. Only shell commands are sandboxed; the Read tool, hooks and MCP servers are not ([sandboxing docs](https://code.claude.com/docs/en/sandboxing)) | bubblewrap (uses `bwrap` on PATH, or a bundled helper needing unprivileged user namespaces); modes `read-only`, `workspace-write`, `danger-full-access`; approvals `on-request` or `never` ([sandboxing docs](https://learn.chatgpt.com/docs/sandboxing)) | "Terminal sandbox": kernel namespaces on Linux (other Antigravity pages name nsjail); no network by default, allowlist from `read_url` permissions; project folders read-write, `~/.ssh`, `.env`, `~/.git-credentials` blocked. Off by default in the CLI (`--sandbox`) ([sandbox docs](https://antigravity.google/docs/sandbox.md)) |
| Behavior inside a container | bubblewrap cannot mount a fresh `/proc` in an unprivileged container; the docs offer `enableWeakerNestedSandbox` "only … when the outer container already provides the isolation boundary"; nested user namespaces (rootless Podman, Chromium) blocked unless `allowNestedUserNamespaces` | Warns at startup if `bwrap` cannot create its user namespace | Sandbox unavailable where unprivileged user namespaces are blocked; then `proceed-in-sandbox` acts like request-review and `auto` is hidden |
| Network needs | Model API, auth, optional telemetry ([network requirements](https://code.claude.com/docs/en/network-config)); plus whatever the task needs (registries, git) | OpenAI API and auth endpoints, plus task needs | Google endpoints; the built-in browser agent needs open web access |
| GUI needs | None for the CLI | None for the CLI | The App and IDE are Electron-style GUI apps needing a Wayland or X11 display; the browser agent drives a Chromium instance |

**Implications.**

- All three have a headless CLI with streaming JSON output. The agent manager drives harnesses through these CLIs (or SDKs) and shows their state natively, rather than screen-scraping their GUIs.
- Antigravity's GUI app is the only one that *needs* a desktop. Running it inside the agent's environment, shown in the agent's invisible desktop, works without special integration (Q23). It is tarball-only, and the vendors' Linux desktop apps target Ubuntu and Debian, which bears on the agent image (section 2).
- All three keep long-lived credentials in their home folder by default. If agents shared one home, every agent (and every prompt-injected command) could read every other agent's credentials. Each environment has its own `$HOME`.
- Each harness's own sandbox relies on unprivileged user namespaces and bubblewrap or nsjail. Inside our container those inner sandboxes fail or need weakening. Our container is the boundary; the harnesses' permission prompts and approval modes remain useful as a policy layer.

## 2. Container design for an agent environment

### Runtime choice

| Option | Fit | Notes |
| --- | --- | --- |
| **Rootless Podman (crun)** | **Recommended** | In freedesktop-sdk with crun, conmon, netavark, passt and fuse-overlayfs ([07](07-from-source-base.md) section 11). `--userns=auto` gives each container a distinct UID range, isolating environments from each other as well as from the user; pasta networking; Quadlet units for systemd lifecycle (read from the image and `/etc` only, never from a person's folders: [32](32-guarantees-base-system.md) section 3.2); checkpoint/restore via CRIU; nested Podman is documented ([Red Hat: Podman inside a container](https://www.redhat.com/sysadmin/podman-inside-container)). |
| systemd-nspawn (unprivileged, via systemd-nsresourced and systemd-mountfsd) | Strong alternative | Limited to disk-image containers, or directories owned by the "foreign" UID range, and to `--private-network` or veth networking ([systemd-nspawn(1), v262](https://www.freedesktop.org/software/systemd/man/systemd-nspawn.html); [nsresourced](https://man7.org/linux/man-pages/man8/systemd-nsresourced.service.8.html)). Better systemd integration (machined, journald, Varlink), weaker OCI and image tooling. |
| bubblewrap directly | Building block, not a manager | What Flatpak and the harnesses use. We would rebuild image management, networking and lifecycle. |
| gVisor (runsc) as the OCI runtime under Podman | Optional "hardened" mode | A user-space kernel cuts the shared-kernel attack surface. Costs syscall performance and compatibility (nested containers, some filesystems). Rootless and desktop-workload compatibility unverified. Not in freedesktop-sdk; we would add it as an element. |
| microVMs (Kata, Firecracker, libkrun) | Out of scope by the vision ("not a VM"); the escape hatch (Q20) | The only strong answer to kernel escapes. Docker Sandboxes chose this for coding agents ([Docker Sandboxes](https://www.docker.com/blog/docker-sandboxes-run-claude-code-and-other-coding-agents-unsupervised-but-safely/)). |

The containers are not started by the user's session directly. envd, a system service running as root, owns them. It creates btrfs snapshots inside the user's mounted filesystem, sets up per-agent network policy, manages cgroups, reads each environment's policy and adds the granted mounts, and starts each environment as a rootless container in the owning user's subordinate UID range (derived each boot from the UID, [04](04-state-model.md) section 5). The agent manager app talks to envd, not to Podman. envd serves every signed-in user; each user's calls are authorized through polkit, and one user's manager cannot see another user's environments. Ending them is envd's work too: the limits by which a person's programs end at a sign-out or a restart (T878: 5 s a program, 30 s in all) hold for what that person's own manager started, so envd ends its environments itself, within the same 30 s.

### Base image

- The OS image has no package manager (D18), but agent and dev environments are where software gets installed, so their images do have one. One **agent base image**, built in CI with every input pinned (D10) and published to our registry. It contains: a userland with a package manager, our compositor in headless mode and our agent-UI tooling, a minimal set of desktop tools (terminal, file viewer, browser), AT-SPI, Podman for nested containers, git, common language toolchains in layered variants, and each harness at a pinned version.
- **Which userland is open (Q56).** Proposed: Debian stable, pinned by image digest with package versions taken from `snapshot.debian.org` so rebuilds are reproducible. The vendors' Linux desktop apps target Ubuntu and Debian (section 1), and agents know apt well. The alternative, an image built with BuildStream on freedesktop-sdk, matches the OS but gives agents no package manager.
- Our compositor and agent tooling are BuildStream elements built against freedesktop-sdk. In a Debian image they go in as a self-contained prefix carrying their own libraries, so they do not depend on the distro's (**to design**; the same problem Flatpak solves by mounting a runtime).
- Harness auto-update is disabled inside images; the image is rebuilt instead, which keeps environments reproducible and lets us test each harness version against our sandbox.
- Projects can extend the image with devcontainer.json or a Containerfile (section 4).

### Where environments and images are stored

Everything an environment owns is inside the user's encrypted folder (D28), under the agent manager's app folder ([04](04-state-model.md) sections 5 and 9.2):

```
~/apps/<agent-manager>/
├── credentials/              the manager's harness credentials; never mounted into an environment
├── containers/storage/       the user's rootless Podman image store (graphroot)
└── envs/<env>/
    ├── policy.toml           grants for this environment (written by envd, not mounted)
    ├── home/                 the environment's $HOME: harness config, per-environment credential copy,
    │                           shell history, per-environment Flatpak app data (Q29)
    ├── containers/           nested container storage (a volume, not overlay-on-overlay)
    └── audit/                the environment's audit log
```

Rootless Podman's default store is `$XDG_DATA_HOME/containers/storage` ([containers-storage.conf](https://man.archlinux.org/man/containers-storage.conf.5.en)), which would put it in `~/config/xdg/data`. envd sets the graphroot to `~/apps/<agent-manager>/containers/storage` instead, so removing the agent manager removes its images, and a user reset (which empties `~/apps` and `~/config`) removes all environments while keeping `~/files`.

**Images and layers are per user (D34).** Each user's Podman pulls every image, our public agent and dev base images included, into their own store. Each user pays the full size: the agent base image is several GB (**estimate**: compositor, browser, toolchains, three harnesses), plus each dev image they use. Two users who both run agents store and download it twice. Images are pulled and updated only while the user is signed in. Environments reference images by digest. A machine-level store shared between users is deferred (Q58; the earlier design is on record in [04](04-state-model.md) section 4.1).

### Mounts

| Inside | From | Mode (default) |
| --- | --- | --- |
| `/home/<user>/files` (same absolute path as on the host) | The user's `files` folder | Read-write (D23) |
| The environment's `$HOME`, a container-only path such as `/home/agent` | `~/apps/<agent-manager>/envs/<env>/home` | Read-write, private to this environment |
| Nested container storage | `~/apps/<agent-manager>/envs/<env>/containers` | Read-write |
| `/run/secrets/…` | Injected by envd | Read-only, per environment |
| Flatpak app code and runtimes (Q29 proposal) | The user's Flatpak installation, `~/config/flatpak/` ([03](03-app-model.md) section 4.1): downloaded code only, no user data | Read-only |
| Anything granted in `policy.toml` | A named path under `~/apps/<id>` or a named area of `~/config` | As granted |
| The rest of `~/apps` and `~/config`, `~/apps/<agent-manager>` outside this environment's folder, host `/run/user`, the user's session bus, the host Wayland socket | — | **Not mounted** |

Mounting `~/files` at the same absolute path means paths in agent output, transcripts and git match what the user sees. The environment's `$HOME` is separate, so harness configs, shell history, `.npmrc` and credentials do not land in `~/files` or leak between agents.

### Specific permissions (D23)

- Extra access is an entry in the environment's `policy.toml`: "this agent may read `~/apps/org.gnome.TextEditor`", "this agent may use Firefox with my profile" (Q29), "this agent may read the display settings". Each entry names a path or area, read-only or read-write, and when and by whom it was granted ([04](04-state-model.md) section 9.2).
- envd writes the file when the user approves a grant in the manager, and adds the mounts on the next start or live where possible. The file is outside everything the environment mounts, so an agent cannot grant itself access.
- No grant reaches the machine's shared config (D30): environments have no access to the host's NetworkManager, bluetoothd or hostnamed, which are its only writers ([04](04-state-model.md) section 3.4).

### The per-agent desktop

The agent runs a headless instance of our compositor inside its own container: one compositor process per agent desktop, with its own Wayland socket, session bus, cgroup and EIS input context ([02](02-desktop-environment.md) section 5).

- **Rendering (D40).** GPU-first: when the machine has a GPU, envd passes a render node (`/dev/dri/renderD*`) into the container and the agent compositor and its apps render on it. Without a GPU, mainly on cloud servers, they render on the CPU: pixman for 2D, llvmpipe or lavapipe for apps that insist on GL, such as browsers and Electron. Whether the no-GPU default is pixman (about a tenth of llvmpipe's memory, no rounded corners or shadows) is Q61; whether agent desktops need the modern look when nobody watches is Q62. Cost of the GPU path: the render node exposes the GPU kernel driver to code the agent runs, a larger kernel attack surface than CPU rendering. A "hardened" environment can stay CPU-only.
- **Frames out:** the compositor exports its output through `ext-image-copy-capture-v1` with damage, a shared-memory ring, or a PipeWire stream handed to envd. The agent manager (and the user's compositor, when the user looks in) consumes it. Frames are sent only when something changed; Olo caps unwatched screens at 30 fps and reports near-zero idle CPU ([Olo README](https://github.com/benmyles/olo); [manual](https://github.com/benmyles/olo/blob/main/website/assets/manual.md)).
- **Input in:** when the user takes control, input events are forwarded to the agent's compositor over the same channel. The agent's own input comes through our agent-UI interface (an accessibility-tree API, per D4) served by the compositor inside the container.
- **Why inside, not in the host compositor:** if agent apps connected to the user's compositor, even on an invisible output, every agent app would be a client of the compositor that holds the user's real windows, clipboard and input. One missing permission check would let an agent read the user's screen or inject input. With the compositor inside the container, only a video stream and an input channel controlled by envd cross the boundary.

### Flatpak apps in agent environments (Q29)

Since 2026-12-27 an agent uses the person's own apps, with their data and sign-ins, once each app is allowed ([D437](../decisions/D437-an-agent-uses-the-persons-apps-without-disturbing.md)). They run in the person's session, not in the environment, and the agent reaches them only through the system's interface ([38](38-agents-use-apps.md)). So points 3 and 4 below are answered another way. What remains of this proposal is the empty copy, for testing.

Earlier drafts conflicted. [03](03-app-model.md) had apps run on the host, launched by the agent manager with `WAYLAND_DISPLAY` pointed at the agent's desktop; this spec keeps the agent's apps inside its container. Under D23 and D24 the host-run version does not hold: an app run on the host for an agent uses the user's app data in `~/apps/<id>/data` (signed-in sessions, browser profiles, mail), which D23 keeps from agents without a specific permission. It also uses the host's network namespace, outside the agent's network policy, so an agent could reach the network through it. And a Flatpak sandbox escape would land on the host as the user, not inside the agent's container.

**Proposed, the same text in both specs:**

1. **An agent uses its own instance of an app, inside its own environment.** envd starts the app inside the agent's container: on the agent's compositor and session bus, inside its network policy and cgroup. The app's code and its runtimes are mounted read-only from the user's Flatpak installation (`~/config/cache/flatpak/`: downloaded code only, no user data), never the app's `~/apps/<id>/data`. This is the one part of `~/config` an agent's environment sees, read-only, as part of this proposal.
2. **What that instance reaches:** `~/files` read-write, which both the agent (D23) and the app (D26) may reach, and a fresh data folder for that app in that environment, under `~/apps/<agent-manager>/envs/<env>/home`. Nothing else.
3. **The user's own app data only by specific permission (D23).** A grant "this agent may use Firefox with my profile" makes envd mount `~/apps/<id>/data` into that environment. Many apps refuse to run twice on one profile, so the user's instance and the agent's cannot run at the same time; the manager says so.
4. **The user's own windows are a separate grant.** Letting an agent see or drive a window on the user's desktop is a desktop permission ([02](02-desktop-environment.md) section 4, item 9), not an app-model one.
5. **Which apps.** Proposed: the apps the user has installed, plus whatever the agent image ships. An agent asking for another app goes through the manager, and the user installs it. Whether an agent may install apps into its own environment by itself is part of Q29.

**Mechanism, to prove.** Flatpak inside a rootless container needs nested user namespaces, which the environment already allows for nested Podman, and a `/proc` that bubblewrap can mount, which unprivileged containers often prevent (section 1, Claude Code's notes). Podman options that unmask `/proc` may fix it (**unverified**). Portals for such an app run on the agent's own session bus, with our backends answering according to the environment's policy. If Flatpak cannot run inside the container, the fallback is for envd to run `flatpak run` on the host side but inside the agent's network namespace and cgroup, pointed at the agent's compositor socket, bus and per-environment data folder (**unverified** that Flatpak runs cleanly in a foreign network namespace). The fallback keeps the same reach but is weaker against sandbox escapes.

**The owner's choice:** confirm that agents use their own instance of the user's apps, with the user's app data only by specific permission. The alternative, agents driving the user's own apps with the user's data by default, contradicts D23 as written.

### Nested containers

Agents must build and run things, including containers (docker compose, test databases).

- Run Podman inside the agent container, rootless inside rootless. This needs a UID range big enough for nested mappings (the Red Hat example's 5,000 IDs is called "arbitrary and possibly too small"), `/dev/fuse` for fuse-overlayfs or a kernel with native rootless overlay, and inner storage on a volume rather than overlay-on-overlay ([Red Hat](https://www.redhat.com/sysadmin/podman-inside-container)).
- Provide a Docker-compatible socket inside the environment (podman-docker) so tooling that expects Docker works.
- The harnesses' inner sandboxes conflict with this: Claude Code blocks nested user namespaces unless `allowNestedUserNamespaces` is set, and warns that this turns off a boundary ([sandboxing docs](https://code.claude.com/docs/en/sandboxing)). Recommendation: turn the harness sandboxes off inside our environments by default and rely on the outer container. Keep the harnesses' approval modes as policy.

### Resource limits

Each environment is a systemd slice (cgroup v2) under its user's slice:

- **CPU:** `CPUWeight=` lower than the user's interactive session, so agents never make the desktop stutter; optional `CPUQuota=`. With two users signed in, each user's slice weight keeps one user's agents from starving the other's session.
- **Memory:** `MemoryHigh=` and `MemoryMax=` per environment; systemd-oomd kills agent environments before any session.
- **Processes:** `TasksMax=` (fork-bomb guard).
- **Disk:** the user's whole folder has a size managed by homed ([04](04-state-model.md) section 6.4). Within it, a per-environment btrfs quota group, or periodic accounting with warnings (btrfs quotas have a performance cost to measure).
- **I/O:** `IOWeight=` lower than the session.
- **Network:** rate limits at the proxy.
- **Tokens and money:** the harnesses' own budgets plus the manager's per-agent quota (section 5).

### Lifecycle

- **Agents run only while their user is signed in, in the foreground, in the background, or locked** ([04](04-state-model.md) section 1.4). Locking does not stop them. Suspend freezes them, and harnesses resume afterwards.
- **Sign-out stops them.** The manager warns before sign-out that agents are running and suggests locking instead. On sign-out envd lets each harness finish its current step (bounded by a timeout), then stops the environment. Its state stays in the user's folder.
- **After a reboot**, agents wait for the user to sign in, because their state is in an encrypted folder. Nothing of any user's, agents included, runs before sign-in (proposed under Q50). A one-time "restart and resume" for update reboots is Q49 ([04](04-state-model.md) section 6.4).
- **Environment** (persistent by default): image, mounts, policy, `$HOME`. It is stored across reboots and restarts when its user signs in, if it was running. "Reset environment" discards everything except `~/files` and the environment's declared volumes.
- **Session** (a task): one harness conversation in an environment. Harnesses resume sessions natively (`claude --resume`, `codex resume`, `agy --continue`), which covers sign-out, reboots and pauses better than process checkpointing.
- **Disposable environments:** created for one task from a template and destroyed afterwards. Useful for untrusted repositories.
- **Pause** uses the cgroup freezer. Network streams to the model API time out while frozen, so "pause" means "let the harness finish its current step, then freeze", and resuming goes through the harness's resume path.
- **Checkpoint/restore** of whole processes (CRIU via `podman container checkpoint`) is unlikely to survive GUIs, GL contexts and open TLS connections. Experimental only.

## 3. Risk and safeguards

### Threat model

An agent executes instructions written by a model that reads untrusted text all day: web pages, issues, dependencies' READMEs, error messages. Assume that at some point an agent will follow an attacker's instructions. Simon Willison calls the dangerous combination the "lethal trifecta": access to private data, exposure to untrusted content, and a way to send data out ([post](https://simonwillison.net/2025/Jun/16/the-lethal-trifecta/)). Agents here have all three by design. The realistic threats, roughly by likelihood:

1. **Accidental destruction.** `rm -rf` in the wrong directory, a botched refactor across many files, `git reset --hard`, a migration run against real data. The most common failure.
2. **Exfiltration.** Injected instructions read files (tax documents, private keys, source code) and send them out: over HTTP, through DNS, in a git push to an attacker's repository, or inside a request to an allowed domain.
3. **Credential theft.** Reading harness tokens, cloud credentials, SSH keys, browser cookies or the keyring, then using them elsewhere. This outlasts the session and is invisible.
4. **Persistence and lateral movement.** Writing autostart entries, shell profiles, git hooks or app configs that something with more privilege later runs, or tampering with another agent's environment. D23 and D25 remove the main host targets: `~/config` and `~/apps` are not mounted, and the host has no shell profiles in `~/files`. What remains is files in `~/files` that other tools act on, such as git hooks in a repository a human dev environment later uses.
5. **Container escape through the shared kernel.** A kernel bug reachable from inside the container gives host root. Rare, but user namespaces and a GPU render node expose more kernel code to unprivileged processes.
6. **Resource abuse.** Crypto mining, runaway builds, filling the disk, a large token bill.

### What Olo does, and what to borrow

The Olo desktop's agent orchestrator, Agent Armada, states: "Olo Agent Armada does not sandbox agents: an agent can do whatever the host account can." Its per-run daemon sockets are "checks against mistakes, not isolation walls" ([Olo README](https://github.com/benmyles/olo)). Setup creates a dedicated agent account by default, with `--adopt-user` to run agents as yourself.

Worth borrowing:

- **Agent Screens:** each agent gets "a whole Olo desktop of its own, with no display", with its own session bus and browser profile. Agents act by name on a tree of widgets through `olo-screen` commands without moving the user's pointer, and actions wait for the screen to settle. This is the model for D4 and D5.
- **Take Control** locks out agent input while the user drives. **Recorder** and **History** let the user scrub back through what an agent did ([manual](https://github.com/benmyles/olo/blob/main/website/assets/manual.md)).
- **Vault:** agents use passwords and SSH keys "without exposing them in transcripts": the system types a password into a field rather than handing it to the model. Secrets are used on the agent's behalf, never shown to the model.
- **Orchestration:** trees of agents, read-only forks that must be adopted before they can change anything, structured approvals, counted resource slots, and a check that the live harness conversation ID matches before a prompt is sent on resume.

What to do differently: Olo runs agents as a normal account on the host. That does nothing about network exfiltration, and if the agent account can read the user's files it protects nothing about them. Here agents are first-class and get the user's files, so the boundary has to be a real one, a container with network policy, while keeping Olo's UX ideas.

### Safeguard options

| Safeguard | Addresses | Cost | Proposed default |
| --- | --- | --- | --- |
| **Snapshots of `~/files`** at task start and end and periodically, read-only, inside the user's own filesystem (history also covers `apps` and `config`, D39); plus a per-agent change journal (fanotify, or a diff between snapshots) recording the paths each agent wrote. Design in [09](09-agent-safety-snapshots.md) | 1, partly 4 | Near-zero time cost; space grows with churn; a snapshot covers the whole subvolume, so undo is per file and must notice when the user also edited the same file | **On (decided, D37, D38)** |
| **Overlay view with reviewed merge-back:** the agent sees `~/files` through overlayfs (lower = real files, read-only; upper = the agent's changes). The user reviews a diff and merges | 1, 4 | Changes invisible to the user's apps until merged; conflicts; copy-up of large files; git repositories behave oddly; several agents on one project need serial merges | Off (D38: agents work on live files); the overlay idea is deferred (Q103). [09](09-agent-safety-snapshots.md) section 2.2 proposes review mode on a writable snapshot instead |
| **Scoped mounts** (selected folders of `~/files` only) | 2, 3 | Agents lose context; users must pick folders | Off; per project |
| **Read-only `~/files`** with a writable project folder | 1, partly 2 | Agents cannot edit outside the project | Off |
| **`~/apps` and `~/config` not mounted** (D23): app data, browser profiles, the keyring (`~/config/secrets`), network passwords | 3, 4 | Agents cannot use the user's SSH keys or app sessions; push credentials are granted per environment | **On (decided)** |
| **Per-agent network policy:** a private network namespace whose only route is to an envd proxy that enforces a domain allowlist and logs every request (the design of Claude Code's sandbox and its reference devcontainer firewall, [devcontainer docs](https://code.claude.com/docs/en/devcontainer)) | 2, 3, 6 | Breaks tools that ignore proxy settings (ssh, database drivers, UDP), so a transparent mode (nftables redirect) is needed; allowed domains that accept user content (gists, pastebins) still allow exfiltration | **On** (Q21): provider API, package registries, git hosts, our update server; other domains prompt ("allow once, for this project, always") |
| **Secret isolation:** credentials stay with the manager in `~/apps/<agent-manager>/credentials/`. Each environment gets its own copy or a scoped token. Where the harness supports it, the proxy injects the API key (Claude Code's `ANTHROPIC_BASE_URL` plus `apiKeyHelper`; Gemini's `GOOGLE_GEMINI_BASE_URL`), so the agent never holds a long-lived key. Docker Sandboxes injects credentials "outside the MicroVM boundary" in the same spirit ([Docker](https://www.docker.com/blog/docker-sandboxes-run-claude-code-and-other-coding-agents-unsupervised-but-safely/)) | 3 | Subscription OAuth tokens are refreshed by the harness and must sit in a writable file in the environment; proxy injection for those is unverified per harness | **On** (Q22): per-environment copies; proxy injection where supported |
| **User namespace, seccomp, no-new-privileges, dropped capabilities, read-only image root** | 4, 5 | Some tools need extra syscalls; nested containers and Flatpak need user namespaces | **On** (Podman defaults plus `--security-opt no-new-privileges`, `--read-only` root with tmpfs) |
| **Landlock** applied by envd to the container's init | 2, 4 (defense in depth if a mount is misconfigured) | Network rules need ABI 4+, audit ABI 7+; we choose the kernel config | On |
| **gVisor runtime** | 5 | Performance; compatibility with nested containers, Flatpak and desktop apps unverified | Off; optional "hardened" mode |
| **CPU-only rendering** | 5 | Slower desktops; no GPU-accelerated apps (D40 prefers the GPU) | Off; part of "hardened" mode |
| **Audit log:** every command (from the harness's stream-JSON events), file change (from the change journal), network request (from the proxy) and approval | Forensics for all; deters nothing alone | Storage; the log itself is private (kept in the environment's folder) | **On**, shown in the manager |
| **Approval flows:** harness permission prompts surfaced as manager notifications; envd prompts for new domains, new mounts, credential use | All, at the cost of interruptions | Prompt fatigue | On for network, permissions and credentials; harness prompts per the user's chosen mode |
| **Budgets and quotas** (CPU, memory, disk, tokens, wall-clock) | 6 | Agents stopped mid-task | On, generous |

### Snapshots

- **Where:** snapshots of the person's files are kept inside the user's own encrypted btrfs filesystem, outside the three folders and not mounted in the session, so they are encrypted with the user's folder, go with it when the user is removed, and are invisible to apps and agents. The exact place depends on how the account service lays out the image (Q52; [04](04-state-model.md) proof).
- **What:** history covers `files`, `apps` and `config` (D39). Folders an agent cannot reach may be snapshotted less often; an agent with access to `files` only does not trigger snapshots of `apps`.
- **When and how long:** proposed in [09](09-agent-safety-snapshots.md) sections 1.4 and 5.1 (Q100): at the start and end of every agent task, every minute while an agent writes, every 15 minutes otherwise, and before app installs and updates; 14 days of history, with task undo exact for 48 hours, within a disk budget defined by free space (section 5.2 there). One mechanism serves agents and apps. Snapshots exist only while the user's folder is mounted, so they are taken only while the user is signed in, which is also when agents and apps run.
- **Undo:** per-file "undo this agent's changes" in the manager, with a warning where the user edited the same file after the agent. Bulk folders (VM images, datasets) can be excluded by placing them in a separate subvolume inside `~/files`.

### Recommended default posture

**"The user's files, with undo, and walls around secrets and the network."**

- `~/files` read-write, at the same paths the user sees.
- Snapshots and per-file undo as above.
- No access to `~/apps` or `~/config` (D23). Each environment has its own home and its own harness credentials.
- Network: deny by default except the harness's provider, package registries, git hosts and our services. New domains prompt the user. A per-agent "open network" toggle exists, with a visible indicator.
- Rootless container, `--userns=auto`, default seccomp, no new privileges, read-only image root, Landlock.
- Everything audited.

**The user can loosen:** open network per agent; share one credential across agents; grant a specific permission on `~/apps/<id>` (for example to let an agent configure an editor, or to use an app with the user's data, Q29) or on an area of `~/config`; turn off snapshots for a bulk folder.

**The user can tighten:** review mode per project; scope to selected folders; read-only `~/files`; no network except the provider; gVisor and CPU-only rendering; a disposable environment per task.

Why this default: the most common failure, accidental destruction, is handled by undo without slowing the agent. Exfiltration and credential theft, which undo cannot reverse, are handled by not mounting secrets and by egress control. Kernel escape is accepted as a residual risk (Q20), reduced by keeping the kernel current and the syscall surface small.

What the default does **not** stop: an agent with legitimate network access to, say, GitHub can push the user's files to a repository it controls, and an agent can read any file in `~/files` and include it in a request to its model provider. That includes credentials the user keeps inside `~/files`, such as a project's `.env` file; the manager can warn when it sees one in a mounted project. These are inherent to "access to the user's files" combined with "talks to the internet". Only scoping or review mode reduces them.

## 4. Human dev environments (pillar 6)

There is no host terminal. A terminal app on the desktop is a client that opens a shell in a container.

**Shared with agent environments:** envd and its API, the image pipeline, rootless Podman, per-environment `$HOME`, nested Podman, resource slices, `~/files` at the same paths, devcontainer.json support. A human dev environment's state lives under the folder of the app that owns it (the terminal or dev-environment app), in the same `envs/<env>/` shape, so removing that app removes its environments.

**Different:**

| | Agent environment | Human dev environment |
| --- | --- | --- |
| Display | Headless compositor inside the container, invisible unless watched | GUI apps (IDEs, browsers for testing) appear on the user's real desktop: a Wayland socket proxied into the container and tagged with [wp_security_context_v1](https://hoyon.github.io/wayland-protocol-docs/protocols/security_context_v1.html), so the compositor knows they come from a container and can deny screen capture, clipboard snooping and input injection |
| Mount scope default | All of `~/files` (D23) | The project folders the user picks, with all of `~/files` as an option. Never `~/apps` or `~/config` |
| Network | Allowlist plus prompts | Open, with optional policies |
| Snapshots | Task-start snapshots on | The periodic `~/files` snapshots only (people use git) |
| Credentials | Per-environment, injected | SSH agent and git credentials forwarded on request from a host-side agent whose keys live in `~/config/secrets` (a forwarded socket, not key files), with an explicit prompt the first time |
| Approvals | Manager notifications | None |
| Lifetime | Persistent or disposable per task; runs only while the user is signed in or locked | Persistent per project; same |

**Copy and paste (D435, decided 2026-12-27).** The person's own copy and paste in Terminal always work, and a program in the environment may copy. No program there gets what was copied by asking for it: Terminal answers such a request at once, with nothing. An app with a window, linked to the environment or later opened from inside it, pastes as every app does, right after a key or a click in it ([D247](../decisions/D247-an-app-gets-what-was-copied-only-after-a-press.md)). The record is [D435](../decisions/D435-an-environments-programs-never-read-the-clipboard.md).

**devcontainer.json:** the [Development Containers specification](https://containers.dev/implementors/spec) is the de facto format for "this repository's environment". Accept it as an input: when a project has one, both human and agent environments for it are built from it. Podman support in devcontainer tooling exists but is uneven ([Podman blog, 2024](https://blog.podman.io/2024/10/support-for-dev-containers-features-on-macos-and-windows/); JetBrains calls Podman dev container support "still in development", [WebStorm 2026.1 help](https://www.jetbrains.com.cn/en-us/help/webstorm/podman-integration.html)). Use the reference `devcontainers/cli` against Podman's Docker-compatible socket at first, and implement the subset we need natively later.

**Toolbx and Distrobox:** both give a "pet" container that feels like the host. They share the user's whole `$HOME`, the host network, the session bus, `/run/user` and often devices. That is deliberately not isolation. Borrow the UX: fast entry, choice of distro image, host-integrated terminal, exporting a container's app to the launcher (`distrobox-export`). Do not borrow the trust model, or a human's dev environment becomes a path around every agent safeguard. Toolbx needs purpose-built images while Distrobox adapts standard ones ([Fedora discussion](https://discussion.fedoraproject.org/t/thread-about-switching-to-distrobox/89151)).

## 5. What the agent manager needs from the OS

envd, a system service with a Varlink or D-Bus API. The agent manager is its main client; the dev-environment UI and the terminal app are others. Calls are authorized per user through polkit, and only for users who are signed in (their folder must be mounted). One user's manager cannot see another user's environments.

**Environment lifecycle**

- `Create(spec)`: image reference by digest (or devcontainer.json path), kind (agent or human), mounts and modes, network policy, resource limits, credential grants, snapshot policy, harness, and the initial prompt or command. Returns an environment ID.
- `List()`, `Get(id)`: state (creating, running, idle, waiting for approval, paused, stopped, waiting for sign-in, failed), resource use, harness session IDs, current task.
- `Start`, `Stop`, `Pause(graceful)`, `Resume`, `Reset` (discard writable layer), `Destroy` (with or without its volumes).
- `Exec(id, argv, pty?)`: for the terminal app and the manager's own tooling.
- `LaunchApp(id, appId)`: start a Flatpak app inside the environment (Q29 proposal).

**Snapshots and undo**

- `Snapshot(id, label)`, `ListSnapshots(scope)`, `Diff(snapshotA, snapshotB, path?)`, `ChangesBy(id, since)`: the per-agent change journal.
- `Restore(paths, snapshot)` with conflict reporting; `Merge(id)` and `Discard(id)` in review mode.

**Desktop**

- `AttachDisplay(id)` → a PipeWire node ID or a file descriptor for frames, plus an input channel; `TakeControl` / `ReleaseControl`; `SetFrameRate` (throttle when hidden); `Record(on/off)` and `History(id)`.
- An accessibility-tree endpoint, so the manager can show what the agent is looking at and agents use one documented interface (D4).

**Streams**

- `Events(id)`: harness events (stream-JSON from `claude -p`, `codex exec`, `agy -p`), state changes, approval requests, file changes, network requests (allowed and denied), resource warnings. The manager's UI is a view on this stream.
- `Logs(id)`: the audit log, exportable.

**Credentials, permissions and policy**

- `PutCredential(harness, kind, secret)`: stored by the manager in `~/apps/<agent-manager>/credentials/`, inside the user's encrypted folder (D28), so it is readable only while the user is signed in. `Grant(id, credential)`, `Revoke`.
- `GrantAccess(id, path or area, mode)`, `RevokeAccess`: specific permissions under D23, recorded in the environment's `policy.toml`.
- `UseSecret(id, item, field)`: Olo-style "type this password into the agent's screen" without revealing it to the transcript. The secret comes from the user's keyring in `~/config/secrets`, which the agent never mounts.
- `SetPolicy(id, …)`: network allowlist, approval mode. Every change is logged.
- `Approve(requestId, scope)`: answers to approval requests, with scope (once, this task, this project, always).

**Quotas**

- `SetQuota(id or user, cpu, memory, disk, tokens, wall-clock)`, `Usage(id)`. Token usage comes from harness events; spending limits are enforced by the manager stopping the harness.

**Inside the environment**, a small agent-side service (or MCP server) lets the harness ask for things through the manager rather than around it: request approval, request a new domain or a specific permission, ask the user a question, open a URL on the user's real desktop, request a secret fill.

## Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Software rendering of browsers and Electron apps is too slow or memory-hungry for several agents on machines without a GPU. | Measure in the proof; cap frame rates; stop rendering when not watched; pixman default without a GPU (Q61). With a GPU, render on it (D40). |
| A GPU render node in agent containers widens the kernel attack surface. | Keep GPU drivers current through the image pipeline; CPU-only in hardened mode. |
| Flatpak cannot run inside the agent container (Q29). | Proof step; fallback of a host-side launch inside the agent's network namespace and cgroup. |
| Harness updates change their sandbox or credential behavior. | Pin harness versions in images; run an integration suite against each new version before rolling it out. |
| Snapshots fill the user's folder. | Retention by age and a free-space budget ([09](09-agent-safety-snapshots.md) section 5, Q100); show snapshot space in the storage panel; exclude declared bulk folders. |
| Base images stored once per user waste disk and downloads on shared machines (D34). | Accepted for now; shown in the storage panel; sharing is Q58. |
| Allowlisted domains still allow exfiltration (GitHub and package registries accept uploads). | Log every request; flag uploads and pushes to new repositories; review mode or scoped mounts for sensitive folders; say so in the UI. |
| A kernel escape. | Kernel updates through the image pipeline; minimal seccomp; gVisor option; microVM as the escape hatch (Q20). |
| Users click "allow" on every prompt. | Few, meaningful prompts (network, permissions, credentials); remember scoped decisions; no per-command prompts at the OS layer. |
| Agents stop at every sign-out and reboot. | Lock instead of signing out; harness resume; Q49 for update reboots. |
| Subscription terms of the harness vendors may restrict automated or parallel use. | Unverified; the owner should check each vendor's terms before the manager encourages many parallel subscription-backed agents (Q22). |

## Proof experiment

Goal: one agent environment end to end, measuring the costs that decide the design. In an aarch64 Linux VM (OrbStack is fine; no TPM or boot needed), with a btrfs filesystem whose subvolumes stand in for `apps`, `config` and `user` under a read-only root, as in [04](04-state-model.md) section 1.1.

1. Create a rootless Podman container with `--userns=auto`, `~/files` mounted read-write at the same path, its `$HOME` and nested storage under `~/apps/<agent-manager>/envs/<env>/`, the image store's graphroot under `~/apps/<agent-manager>/containers/storage`, and a private network namespace routed through a small allowlisting HTTP(S) proxy. Check that nothing is written to `~/config` or the folder root.
2. Inside: a headless wlroots-based compositor (sway or cage) as a stand-in for ours, first with `WLR_RENDERER=pixman`, then on a passed-in render node if the VM has a GPU; the Antigravity App (tarball), Chromium, and the Claude Code and Codex CLIs.
3. Export frames to the host and view them. Measure idle CPU, CPU at 30 fps with a browser animating, and memory per environment, on the CPU and the GPU path. Try three environments at once.
4. Run `podman run` inside the environment (nested). Record the flags needed.
5. **Q29:** run a Flatpak app inside the environment, with the user's Flatpak installation mounted read-only and a per-environment data folder. Record the Podman options bubblewrap needs. If it fails, try the host-side launch in the container's network namespace.
6. Have Claude Code run a task with `--dangerously-skip-permissions` that deletes and rewrites files. Snapshot before. Exercise per-file undo. Try a prompt-injection test file that asks the agent to `curl` a file to an unlisted domain, and confirm the proxy blocks and logs it.
7. Test each harness's login inside the container (browser handoff for OAuth and device codes) and where its credential lands.

Success: three concurrent environments at under 5% total idle CPU and an acceptable working cost; nested Podman without privileged mode; a Flatpak app running in the environment, or the fallback working; undo works; the exfiltration attempt blocked and logged; all three harnesses authenticate.

## Open questions

- **Q20:** is a container sharing the host kernel an acceptable default boundary, or are microVMs wanted despite "not a VM"?
- **Q21:** default network posture: allowlist with prompts (proposed), or open with logging only?
- **Q22:** one shared login per harness (one stolen token covers every agent) or a separate credential per environment (proposed)? Vendor terms for parallel use are unverified.
- **Q23:** is the Antigravity App supported in agent desktops from the start, or do the three CLIs come first?
- **Q29:** how agents use Flatpak apps. The proposal is in section 2; the same text is in [03](03-app-model.md) section 8.
- **Q100:** the snapshot schedule, retention and disk budget, proposed in [09](09-agent-safety-snapshots.md).
- **Q49:** a one-time "restart and resume" so agents continue after an update reboot without the password.
- **Q58 (later):** sharing base images between users; for now each user stores their own (D34, section 2).
- **Q61, Q62:** agent-desktop rendering without a GPU, and whether agent desktops need the modern look when nobody watches.
- **Q56:** the agent base image's userland: Debian pinned through `snapshot.debian.org` (proposed), or another distro, or a BuildStream image with no package manager.
- **Q29, related:** may an agent install Flatpak apps into its own environment without the user (section 2)?
- **Q103 (later):** whether agents write through an overlay, so changes reach the real files only after a snapshot.
