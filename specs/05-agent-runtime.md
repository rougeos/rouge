# 05. Agent runtime: environments, isolation, safeguards

Status: **Proposed, awaiting owner decision.** Nothing here is decided. Related: D4, D5, D6, Q7 in [open-questions.md](open-questions.md); [04-state-model.md](04-state-model.md) for the volume layout this spec relies on. The compositor side of agent desktops is covered in [02-desktop-environment.md](02-desktop-environment.md). Written 2026-12-10.

## Summary

**Recommendation.**

1. **Runtime: rootless containers (Podman with crun) driven by a small system service, the "environment daemon".** Each agent gets its own user namespace, its own network namespace and its own cgroup. The agent's desktop runs *inside* the container: a headless instance of our own compositor, rendering in software (pixman or a CPU Vulkan driver), with frames exported to the agent manager over shared memory or PipeWire. The agent's GUI apps never connect to the user's real compositor. Nested containers work through Podman-in-Podman with `/dev/fuse` or native rootless overlay. Unprivileged systemd-nspawn is the credible alternative if the base system is systemd-first.
2. **Default posture: "full access, with undo, and walls around secrets and the network".**
   - **Read-write to user files.** That is the vision, and agents are useless without it.
   - **Not** `~/apps`, `~/config` or any credential store.
   - **An automatic btrfs snapshot** of user files when each agent task starts, plus periodic snapshots, together with a per-agent record of which files it changed. This gives one-click, per-file undo.
   - **Network egress through a per-agent proxy** with an allowlist: the agent's model provider, package registries and git hosts by default. Anything else needs approval.
   - **Model credentials held by the manager** and given to each environment separately, never placed in the shared user-files tree.
   - **Hardening:** rootless, no new privileges, the default seccomp profile, Landlock where useful.
   - **A complete audit log** of commands, file changes and network requests.
3. **What the user can change.** Loosen: open network, a shared credential, no snapshots. Tighten: read-only user files with an overlay "proposed changes" view that the user reviews and merges, folder-scoped access, a stronger runtime (gVisor). Tightening is per agent or per project.
4. **One foundation for agents and human dev environments (pillar 6).** Same daemon, same images, same mounts. They differ in where the desktop shows (invisible headless desktop or the user's real desktop), in network and snapshot defaults, and in who approves actions. devcontainer.json is accepted as an input format. Toolbx and Distrobox are a UX reference, not a security model.

**What would flip it.**

- If the owner wants protection against a kernel exploit from an agent (a shared-kernel escape), containers are not enough. The answer is gVisor (a user-space kernel; compatibility costs) or microVMs. Docker's agent sandboxes chose microVMs for exactly this reason ([Docker: Why MicroVMs](https://www.docker.com/blog/why-microvms-the-architecture-behind-docker-sandboxes/)). The vision says "not a VM" about the desktop. A microVM per agent with a software-rendered desktop is possible but heavier, and needs an owner decision.
- If the owner reads "full access" as access to the whole home including app data and secrets, the default posture loses its credential wall, and network policy becomes the only exfiltration defense.
- If the base system has no btrfs (see 04), snapshot-based undo needs another mechanism (LVM thin snapshots or an overlay). That changes the default from "undo after" to "review before".

## Terms used

- **Harness:** the agent program itself (Claude Code, Codex, Antigravity). It calls a hosted model and runs tools on the machine.
- **Environment:** the container an agent (or a person) works in: a root filesystem image, mounts, network policy, resource limits and a desktop.
- **Rootless container:** a container started by an ordinary user, in which "root" is mapped to an unprivileged range of user IDs (a *user namespace*).
- **seccomp:** a kernel filter on which system calls a process may make.
- **Landlock:** a Linux security module that lets an unprivileged process restrict its own file and network access. Network rules for TCP arrived in Landlock ABI 4, scoping of signals and abstract Unix sockets in ABI 6, audit logging in ABI 7, and UDP rules in ABI 10 ([kernel docs](https://docs.kernel.org/7.2/userspace-api/landlock.html)). The kernel version each ABI arrived in is from memory and not re-verified here.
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

- All three have a headless CLI with streaming JSON output. The agent manager should drive harnesses through these CLIs (or SDKs) and show their state natively, rather than screen-scraping their GUIs.
- Antigravity's GUI app is the only one that *needs* a desktop. It is also the clearest use of the per-agent desktop: running it inside the agent's environment, displayed in the agent's invisible desktop, works without any special integration. Its 2.0 app is Linux-supported but tarball-only.
- All three keep long-lived credentials in the user's home by default. If the agent's `$HOME` is the user's home, every agent (and every prompt-injected command) can read every other agent's credentials. Each environment must have its own `$HOME`.
- Each harness's own sandbox relies on unprivileged user namespaces and bubblewrap or nsjail. Inside our container, those inner sandboxes either fail or need weakening. Our container is the boundary, and the harnesses' permission prompts and approval modes remain useful as a second, policy-level layer.

## 2. Container design for an agent environment

### Runtime choice

| Option | Fit | Notes |
| --- | --- | --- |
| **Rootless Podman (crun)** | **Recommended** | Mature, OCI-native (matches pillars 2 and 4); `--userns=auto` gives each container a distinct UID range, so environments are isolated from each other as well as from the user; pasta networking; Quadlet units for systemd lifecycle; checkpoint/restore via CRIU; nested Podman is documented ([Red Hat: Podman inside a container](https://www.redhat.com/sysadmin/podman-inside-container)). |
| systemd-nspawn (unprivileged, via systemd-nsresourced and systemd-mountfsd) | Strong alternative on a systemd-first base | Unprivileged mode exists but is limited to disk-image containers, or directories owned by the "foreign" UID range, and to `--private-network` or veth networking ([systemd-nspawn(1), v262](https://www.freedesktop.org/software/systemd/man/systemd-nspawn.html); [nsresourced](https://man7.org/linux/man-pages/man8/systemd-nsresourced.service.8.html)). Better integration with systemd (machined, journald, Varlink), weaker OCI and image tooling. |
| bubblewrap directly | Building block, not a manager | What Flatpak and the harnesses use. We would rebuild image management, networking and lifecycle ourselves. |
| gVisor (runsc) as the OCI runtime under Podman | Optional "hardened" mode | A user-space kernel cuts the shared-kernel attack surface. It costs syscall performance and compatibility (nested containers, some filesystems). Rootless and desktop-workload compatibility unverified. |
| microVMs (Kata, Firecracker, libkrun) | Out of scope by the vision ("not a VM"), kept as the escape hatch | The only strong answer to kernel escapes. Docker Sandboxes chose this for coding agents ([Docker Sandboxes](https://www.docker.com/blog/docker-sandboxes-run-claude-code-and-other-coding-agents-unsupervised-but-safely/)). |

The containers are not started by the user's session directly. A system service, the *environment daemon* (`envd` below), owns them. It runs with enough privilege to create btrfs snapshots, set up per-agent network policy and manage cgroups, and starts each environment as a rootless container under the owning user's delegated UID range. The agent manager app talks to `envd`, not to Podman.

### Base image

- One **agent base image**, built in CI like the OS (pillar 2) and published to the same registry. It contains: a mainstream userland (the same distro family as the base OS, so glibc and tooling are familiar), our compositor in headless mode, a minimal set of desktop apps (terminal, file viewer, browser), AT-SPI and our agent-UI tooling, Podman (for nested containers), git, common language toolchains in layered variants, and each harness installed at a pinned version.
- Harness auto-update is disabled inside images, and the image is rebuilt instead. That keeps environments reproducible and lets us test each harness version against our sandbox.
- Projects can extend the image with devcontainer.json or a Containerfile (section 4).

### Mounts

| Inside | From | Mode (default) |
| --- | --- | --- |
| `/home/<user>` (same absolute path as on the host) | User files subvolume (`@users/<u>/files`) | Read-write (see section 3) |
| Agent's own `$HOME`, for example `/var/home/agent` | `@users/<u>/envs/<env>/home` | Read-write, private to this environment |
| `/run/secrets/…` | Injected by envd | Read-only, per environment |
| Nested container storage | `@users/<u>/envs/<env>/containers` (a volume, not overlay-on-overlay) | Read-write |
| `~/apps`, `~/config`, host `/run/user`, host D-Bus, host Wayland socket | — | **Not mounted** |

Mounting user files at the same absolute path means paths in agent output, transcripts and git match what the user sees. The agent's `$HOME` is separate, so harness configs, shell history, `.npmrc` and credentials do not land in the user's tree or leak between agents.

### The per-agent desktop

The agent runs a headless compositor inside its own container. Our compositor gains a headless backend (wlroots and Smithay both have one; wlroots selects it with `WLR_BACKENDS=headless` and a CPU renderer with `WLR_RENDERER=pixman`, [wlroots env vars](https://codetest.hyprland.org/fdo-mirrors/wlroots/src/branch/master/docs/env_vars.md)). Rendering is on the CPU: pixman for 2D, and llvmpipe or lavapipe (Mesa's CPU GL and Vulkan) for apps that insist on GL, such as browsers and Electron.

- **Frames out:** the compositor exports its output as a PipeWire video stream or through a shared-memory buffer handed to `envd`. The agent manager (and the user's compositor, when the user "looks in") consumes the stream. As Olo notes, a software-drawn screen means copies rather than zero-copy GPU sharing ([Olo README](https://github.com/benmyles/olo)). At agent-desktop sizes and a capped frame rate (Olo caps at 30 fps when nobody watches), the cost is acceptable.
- **Input in:** when the user takes control, input events are forwarded to the agent's compositor over the same channel. The agent's own input comes through our agent-UI interface (an accessibility-tree style API, per D4) served by the compositor inside the container.
- **Why inside, not in the host compositor:** if agent apps connected to the user's compositor (even on an invisible output), every agent app would be a client of the compositor that also holds the user's real windows, clipboard and input. One bug or one missing permission check would let an agent read the user's screen or inject input. With the compositor inside the container, the only thing crossing the boundary is a video stream and an input channel that `envd` controls. The compositor-side spec may still choose to host invisible desktops itself for other reasons. In that case it must tag agent clients with the Wayland security-context protocol ([wp_security_context_v1](https://hoyon.github.io/wayland-protocol-docs/protocols/security_context_v1.html)) and deny them screen capture, clipboard and input-injection globals.
- **Idle cost:** a headless compositor with no damage draws nothing. Stopping the stream when nobody watches keeps CPU use near zero (Olo reports "near-zero idle CPU" for remote screens, [manual](https://github.com/benmyles/olo/blob/main/website/assets/manual.md)).

### Nested containers

Agents must build and run things, including containers (docker compose, test databases).

- Run Podman inside the agent container, rootless inside rootless. This needs a UID range big enough for nested mappings (the Red Hat example's 5,000 IDs is called "arbitrary and possibly too small"). It also needs `/dev/fuse` for fuse-overlayfs, or a kernel with native rootless overlay, and inner storage on a volume rather than overlay-on-overlay ([Red Hat](https://www.redhat.com/sysadmin/podman-inside-container)).
- Provide a `docker` compatible socket inside the environment (podman-docker) so tooling that expects Docker works.
- The harnesses' inner sandboxes conflict with this: Claude Code blocks nested user namespaces unless `allowNestedUserNamespaces` is set, and warns that this turns off a boundary ([sandboxing docs](https://code.claude.com/docs/en/sandboxing)). Recommendation: turn the harness sandboxes off inside our environments by default, and rely on the outer container. Keep the harness's approval modes as policy.

### Resource limits

Each environment is a systemd slice (cgroup v2) under the user's slice:

- **CPU:** `CPUWeight=` lower than the user's interactive session, so agents never make the desktop stutter; optional `CPUQuota=`.
- **Memory:** `MemoryHigh=` and `MemoryMax=` per environment; systemd-oomd kills agent environments before the user session.
- **Processes:** `TasksMax=` (fork-bomb guard).
- **Disk:** a per-environment btrfs quota group, or periodic accounting with warnings (btrfs quotas have a performance cost to measure).
- **I/O:** `IOWeight=` lower than the session.
- **Network:** rate limits at the proxy.
- **Tokens and money:** the harnesses' own budgets plus the manager's per-agent quota (section 5).

### Lifecycle

- **Environment** (persistent by default): image, mounts, policy, `$HOME`. It survives reboots. "Reset environment" discards everything except the user's files and the environment's declared volumes.
- **Session** (a task): one harness conversation in an environment. Harnesses resume sessions natively (`claude --resume`, `codex resume`, `agy --continue`). That covers reboots and pauses better than process checkpointing.
- **Disposable environments:** created for one task from a template and destroyed afterwards (the "agent armada" style of fan-out work). Useful for untrusted repositories.
- **Pause** uses the cgroup freezer. Network streams to the model API will time out while frozen, so "pause" should mean "let the harness finish its current step, then freeze", and resuming should go through the harness's resume path.
- **Checkpoint/restore** of whole processes (CRIU via `podman container checkpoint`) is unlikely to survive GUIs, GPU-less GL contexts and open TLS connections. Treat it as experimental. Filesystem snapshots plus harness resume are the reliable path.

## 3. Risk and safeguards

### Threat model

An agent is a program that executes instructions written by a model, which reads untrusted text all day: web pages, issues, dependencies' READMEs, error messages. Assume that at some point an agent will follow instructions from an attacker. Simon Willison calls the dangerous combination the "lethal trifecta": access to private data, exposure to untrusted content, and a way to send data out ([post](https://simonwillison.net/2025/Jun/16/the-lethal-trifecta/)). Agents on this OS have all three by design. The realistic threats, roughly by likelihood:

1. **Accidental destruction.** No attacker needed: `rm -rf` in the wrong directory, a botched refactor across many files, `git reset --hard`, a migration script run against real data. This is the most common failure, and the one Olo's boundaries target.
2. **Exfiltration.** Injected instructions read files (tax documents, private keys, source code) and send them out: over HTTP, through a DNS query, in a git push to an attacker's repository, or embedded in a request to an allowed domain.
3. **Credential theft.** Reading harness tokens, cloud credentials, SSH keys, browser cookies, or the keyring, then using them elsewhere. This lasts longer than the session and is invisible.
4. **Persistence and lateral movement on the host.** Writing autostart entries, shell profiles, git hooks or app configs that something with more privilege later runs. Or tampering with another agent's environment.
5. **Container escape through the shared kernel.** A kernel bug reachable from inside the container gives host root. Rare, but it does happen: user namespaces expose more kernel code to unprivileged processes.
6. **Resource abuse.** Crypto mining, runaway builds, filling the disk, running up a large token bill.

### What Olo does, and what to borrow

The Olo desktop's agent orchestrator, Agent Armada, states plainly: "Olo Agent Armada does not sandbox agents: an agent can do whatever the host account can." Its per-run daemon sockets are "checks against mistakes, not isolation walls" ([Olo README](https://github.com/benmyles/olo); the brief's paraphrase "a check against mistakes, not a wall" matches this wording). The setup creates a dedicated `olo-agent-armada` account by default to limit exposure, with `--adopt-user` to run agents as yourself.

What it does well, worth borrowing:

- **Agent Screens:** each agent gets "a whole Olo desktop of its own, with no display", with its own session bus and Chrome profile. Agents act by name on a tree of widgets (Olo windows, Chrome pages, and GTK/Qt via AT-SPI) through `olo-screen` commands (`start`, `run`, `wait`, `set`, `click`, `tree`) without moving the user's pointer. Actions wait for the screen to settle ([README](https://github.com/benmyles/olo)). This is the model for D4/D5.
- **Take Control** (⌘K) locks out agent input while the user drives. **Recorder** and **History** let the user scrub back through what an agent did and export video ([manual](https://github.com/benmyles/olo/blob/main/website/assets/manual.md)).
- **Vault:** agents can use passwords and SSH keys "without exposing them in transcripts". `oa screen fill` types a password into a field rather than handing it to the model, and the password manager "shares single items with an Agent Screen when asked". The principle to borrow is that secrets are used by the system on the agent's behalf, never shown to the model.
- **Orchestration:** trees of agents, read-only forks that must be adopted before they can change anything, structured approvals, counted resource slots, a check that the live harness conversation ID matches before a prompt is sent on resume.

What to do differently: Olo runs agents in a normal user account on the host. A separate account protects the user's own files only to the extent that Unix permissions do. It does nothing about network exfiltration, and if the agent account can read the user's files (which the vision requires), it protects nothing about them. Olo itself uses Landlock for its Token Pool capture step, which shows the authors consider kernel sandboxing practical for narrower pieces. This OS's vision makes agents first-class and gives them the user's files. That raises the stakes, so the boundary has to be a real one, a container with network policy, while keeping Olo's UX ideas.

### Safeguard options

| Safeguard | Addresses | Cost | Proposed default |
| --- | --- | --- | --- |
| **btrfs snapshots of user files** at task start and every N minutes (read-only, kept for days), plus a per-agent change journal (fanotify, or a diff between snapshots) recording the paths each agent wrote | 1 (destruction), partly 4 | Near-zero time cost; space grows with churn; snapshots cover the whole subvolume, so undo must be per-file and must notice when the user also edited the same file | **On** |
| **Overlay view with reviewed merge-back:** the agent sees user files through overlayfs (lower = real files, read-only; upper = agent's private changes). The user reviews a diff and merges | 1, 4 | Agent's changes are invisible to the user's other apps until merged; conflicts; copy-up of large files; git repositories behave oddly (copy-up of objects); multiple agents on one project need serial merges | Off; available as "review mode" per agent or project |
| **Scoped mounts** (only selected folders) | 2, 3 | Agents lose context; users must pick folders | Off by default; per project |
| **Read-only mounts** of user files with a writable project folder | 1, 2 partly | Agents can't edit outside the project | Off |
| **Exclude `~/apps`, `~/config`, keyrings, and well-known credential paths** (`.ssh`, `.gnupg`, `.aws`, `.config/gcloud`, `.netrc`, `.git-credentials`, `.env` files: the same list Claude Code and Antigravity deny by default) | 3 | Agents can't use the user's SSH key to push; push credentials must be granted per environment | **On** |
| **Per-agent network policy:** a private network namespace whose only route is to an `envd` proxy that enforces a domain allowlist and logs every request (the design Claude Code's sandbox uses, and that Claude Code's reference devcontainer implements with a firewall script, [devcontainer docs](https://code.claude.com/docs/en/devcontainer)) | 2, 3, 6 | Breaks tools that ignore proxy settings (ssh, database drivers, UDP); needs a transparent mode (nftables redirect) for those; domain allowlists can still be abused through allowed domains that accept user content (GitHub gists, pastebins) | **On**: provider API, package registries, git hosts, our update server; other domains prompt the user ("allow once, for this project, always") |
| **Secret isolation:** credentials stay with the manager. Each environment gets its own copy or a scoped token. Where the harness supports it, the proxy injects the API key (Claude Code's `ANTHROPIC_BASE_URL` plus `apiKeyHelper`; Gemini's `GOOGLE_GEMINI_BASE_URL`), so the agent never holds a long-lived key. Docker Sandboxes injects credentials "outside the MicroVM boundary" in the same spirit ([Docker](https://www.docker.com/blog/docker-sandboxes-run-claude-code-and-other-coding-agents-unsupervised-but-safely/)) | 3 | Subscription OAuth tokens (claude.ai, ChatGPT, Google sign-in) are refreshed by the harness and must sit in a writable file in the environment; proxy injection for those is unverified for each harness | **On**, per-environment credential copies; proxy injection where supported |
| **User-namespace, seccomp, no-new-privileges, dropped capabilities, read-only image root** | 4, 5 | Some tools need extra syscalls; nested containers need user namespaces | **On** (Podman defaults plus `--security-opt no-new-privileges`, `--read-only` root with tmpfs) |
| **Landlock** applied by `envd` to the container's init | 2, 4 (defense in depth: even if a mount is misconfigured, paths outside the allowed set are unreachable) | Needs a recent kernel for network rules (ABI 4+) and audit (ABI 7+) | On where available |
| **gVisor runtime** | 5 | Performance, compatibility with nested containers and desktop apps unverified | Off; optional "hardened" mode |
| **Audit log:** every command (from the harness's stream-JSON events), every file change (from the change journal), every network request (from the proxy), every approval | Forensics for all; deters nothing alone | Storage; privacy of the log itself | **On**, kept with the environment, shown in the manager |
| **Approval flows:** harness-level prompts (permission modes) surfaced as native manager notifications; envd-level prompts for new network domains, new mounts, credential use | All, at the cost of interruptions | Prompt fatigue makes people click "yes" | On for network and credentials; harness prompts per the user's chosen mode |
| **Budgets and quotas** (CPU, memory, disk, tokens, wall-clock) | 6 | Agents stopped mid-task | On, generous |

### Recommended default posture

**"Full access, with undo, and walls around secrets and the network."**

- User files read-write, at the same paths as the user sees them.
- An automatic snapshot at the start of every task, then every 15 minutes while the agent is writing (proposed figure). Retention: 7 days or a disk budget, whichever comes first. Per-file "undo this agent's changes" in the manager, with a warning where the user edited the same file after the agent.
- No access to `~/apps`, `~/config`, keyrings or well-known credential files. Each environment has its own home and its own harness credentials.
- Network: deny by default except the harness's provider, package registries, git hosts and our services. New domains prompt the user. A per-agent "open network" toggle exists, with a visible indicator.
- Rootless container, `--userns=auto`, default seccomp, no new privileges, read-only image root, Landlock where available.
- Everything audited.

**The user can loosen:** open network per agent; share one credential across agents; mount `~/apps/<specific app>` (for example to let an agent configure an editor); turn off snapshots for a large folder (VM images, datasets).

**The user can tighten:** review mode (overlay with merge-back) per project; scope to selected folders; read-only user files; no network except the provider; gVisor runtime; disposable environment per task.

Why this default: the most common failure, accidental destruction, is handled by undo without slowing the agent down. Exfiltration and credential theft, which undo cannot reverse, are handled by not mounting secrets and by egress control. Kernel escape is accepted as a residual risk, reduced by keeping the kernel current and the syscall surface small. The owner should know this residual risk exists.

What the default does **not** stop: an agent with legitimate network access to, say, GitHub can push your files to a repository it controls, and an agent can read any user file and include it in a request to its own model provider. Those are inherent to "full access to user files" combined with "talks to the internet". Only scoping or review mode reduces them.

## 4. Human dev environments (pillar 6)

There is no host terminal. A terminal app on the desktop is a client that opens a shell in a container.

**Shared with agent environments:**

- `envd` and its API, image build pipeline, rootless Podman runtime, per-environment `$HOME`, nested Podman, resource slices, mounts of user files at the same paths, devcontainer.json support.

**Different:**

| | Agent environment | Human dev environment |
| --- | --- | --- |
| Display | Headless compositor inside the container, invisible unless watched | GUI apps (IDEs, browsers for testing) appear on the user's real desktop: a Wayland socket proxied into the container and tagged with wp_security_context_v1, so the compositor knows they come from a container and can restrict capture and input injection |
| Mount scope default | All user files (per vision) | The project folders the user picks, plus optional full access |
| Network | Allowlist plus prompts | Open, with optional policies |
| Snapshots | On | Off, or opt-in (people use git) |
| Credentials | Per-environment, injected | SSH agent and git credentials forwarded from a host agent on request (a forwarded socket, not key files), with an explicit prompt the first time |
| Approvals | Manager notifications | None |
| Lifetime | Persistent or disposable per task | Persistent per project |

**devcontainer.json:** the [Development Containers specification](https://containers.dev/implementors/spec) is the de facto format for "this repository's environment" (image or Dockerfile, features, mounts, env, lifecycle commands, forwarded ports). Accept it as an input: when a project has one, both human and agent environments for that project are built from it. Podman support in devcontainer tooling exists but is uneven ([Podman blog, 2024](https://blog.podman.io/2024/10/support-for-dev-containers-features-on-macos-and-windows/); JetBrains notes Podman dev container support "still in development", [WebStorm 2026.1 help](https://www.jetbrains.com.cn/en-us/help/webstorm/podman-integration.html)). Use the reference `devcontainers/cli` against Podman's Docker-compatible socket at first, and implement the subset we need natively later.

**Toolbx and Distrobox:** both give a "pet" container that feels like the host. They share the user's whole `$HOME`, the host network, the session bus, `/run/user`, and often devices. That is deliberately *not* isolation. Borrow the UX: fast entry, choice of distro image, host-integrated terminal, exporting a container's app to the host launcher (Distrobox's `distrobox-export`). Do not borrow the trust model, or a human's dev environment becomes a path around every agent safeguard (an agent could, for example, write a shell profile into the shared `$HOME` that runs in the human's unrestricted shell). Fedora discussion notes Toolbx needs purpose-built images while Distrobox adapts standard ones ([Fedora discussion](https://discussion.fedoraproject.org/t/thread-about-switching-to-distrobox/89151)).

## 5. What the agent manager needs from the OS

A system service, `envd`, with a Varlink or D-Bus API (Varlink fits a systemd-based system; the manager is its main client, the dev-environment UI and the terminal app are others). Calls are authorized per user via polkit. One user's manager cannot see another user's environments.

**Environment lifecycle**

- `Create(spec)`: image reference (or devcontainer.json path), kind (agent or human), mounts and modes, network policy, resource limits, credential grants, snapshot policy, harness, and the initial prompt or command. Returns an environment ID.
- `List()`, `Get(id)`: state (creating, running, idle, waiting for approval, paused, stopped, failed), resource use, harness session IDs, current task.
- `Start`, `Stop`, `Pause(graceful)`, `Resume`, `Reset` (discard writable layer), `Destroy` (with or without its volumes).
- `Exec(id, argv, pty?)`: for the terminal app and for the manager's own tooling.

**Snapshots and undo**

- `Snapshot(id, label)`, `ListSnapshots(scope)`, `Diff(snapshotA, snapshotB, path?)`, `ChangesBy(id, since)`: the change journal per agent.
- `Restore(paths, snapshot)` with conflict reporting; `Merge(id)` and `Discard(id)` in review mode.

**Desktop**

- `AttachDisplay(id)` → a PipeWire node ID or a file descriptor for frames, plus an input channel; `TakeControl` / `ReleaseControl`; `SetFrameRate` (throttle when hidden); `Record(on/off)` and `History(id)`.
- An accessibility-tree endpoint, so the manager can show what the agent is looking at and so agents use one documented interface (D4).

**Streams**

- `Events(id)`: harness events (stream-JSON from `claude -p`, `codex exec`, `agy -p`), state changes, approval requests, file changes, network requests (allowed and denied), resource warnings. The manager's UI is a view on this stream.
- `Logs(id)`: the audit log, exportable.

**Credentials and policy**

- `PutCredential(harness, kind, secret)`: stored by the manager, encrypted with a TPM-bound key (see 04, `credstore`); `Grant(id, credential)`, `Revoke`.
- `UseSecret(id, item, field)`: Olo-style "type this password into the agent's screen" without revealing it to the transcript.
- `SetPolicy(id, …)`: network allowlist changes, mount changes, approval mode. Every change is logged.
- `Approve(requestId, scope)`: answers to approval requests, with scope (once, this task, this project, always).

**Quotas**

- `SetQuota(id or user, cpu, memory, disk, tokens, wall-clock)`, `Usage(id)`. Token usage comes from harness events; spending limits are enforced by the manager stopping the harness.

**Inside the environment**, a small agent-side service (or MCP server) lets the harness ask for things through the manager rather than around it: request approval, request a new domain, ask the user a question, open a URL on the user's real desktop, request a secret fill.

## Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Software rendering of browsers and Electron apps (Antigravity) is too slow or memory-hungry for several agents at once. | Measure in the proof experiment; cap frame rates; stop rendering when not watched; allow a GPU render node per environment later as an opt-in (it widens the kernel attack surface). |
| Harness updates change their sandbox or credential behavior and break our integration. | Pin harness versions in images; run an integration suite against each new version before rolling it out. |
| Snapshots silently fill the disk. | Retention by age and by space budget; show snapshot space in the storage panel; exclude declared bulk folders. |
| Allowlisted domains still allow exfiltration (GitHub, package registries accept uploads). | Log every request; flag uploads and pushes to new repositories; review mode or scoped mounts for sensitive folders; say so in the UI. |
| A kernel escape. | Kernel updates through the image pipeline; minimal seccomp; gVisor option; microVM as the escape hatch if the owner wants it. |
| Users click "allow" on every prompt. | Few, meaningful prompts (network and credentials only); remember scoped decisions; avoid per-command prompts at the OS layer. |
| Subscription terms of the harness vendors may restrict automated or parallel use. | Unverified; the owner should check each vendor's terms before the manager encourages many parallel subscription-backed agents. |

## Proof experiment

Goal: one agent environment end to end, measuring the costs that decide the design.

1. In an aarch64 Linux VM (OrbStack is fine here; no TPM needed), with btrfs for `/home`: create a rootless Podman container with `--userns=auto`, the user-files subvolume mounted read-write, a separate `$HOME` volume, and a private network namespace routed through a small allowlisting HTTP(S) proxy.
2. Inside: a headless wlroots-based compositor (sway or cage) with `WLR_RENDERER=pixman` as a stand-in for ours, the Antigravity App (tarball), Chromium, and the Claude Code and Codex CLIs.
3. Export frames through `wf-recorder` or a PipeWire screencast to the host and view them. Measure idle CPU, CPU at 30 fps with a browser animating, and memory per environment. Try three environments at once.
4. Run `podman run` inside the environment (nested). Record which flags were needed.
5. Have Claude Code run a task with `--dangerously-skip-permissions` that deletes and rewrites files. Snapshot before. Exercise per-file undo from the snapshot. Try a prompt-injection test file that asks the agent to `curl` a file to an unlisted domain, and confirm the proxy blocks and logs it.
6. Test each harness's login inside the container (browser handoff for OAuth and device codes) and where its credential lands.

Success: three concurrent environments at under 5% total idle CPU and an acceptable working cost; nested Podman working without privileged mode; undo works; exfiltration attempt blocked and logged; all three harnesses authenticate.

## Questions only the owner can answer

1. **Q7:** Does "full access to the user folder" mean read-write to all user files with undo (the proposed default), or should the default be review mode (changes shown as proposals and merged by you)?
2. Does "full access" include `~/apps` and `~/config` (browser profiles, keyrings, app data)? This spec proposes no.
3. Is a shared-kernel container acceptable as the default boundary, or do you want microVM isolation despite "not a VM"?
4. What network posture do you want by default: allowlist with prompts (proposed), or open network with logging only?
5. Should agents use one shared login per harness (convenient; one stolen token covers every agent), or a separate credential per environment (safer; more sign-ins)?
6. Should the Antigravity App (a GUI) be supported inside agent desktops from the start, or should the first version drive all three harnesses through their CLIs only?
7. How much disk are you willing to give snapshots by default (for example 10% of the volume)?
