# Open questions and decisions

The orchestrator maintains this file. It is the single list of what is decided, what is waiting on the owner, and what is waiting on research. Area specs link here instead of keeping their own lists of cross-cutting questions.

Status values: **owner** (waiting on the owner), **research** (analysis in progress, recommendation to follow), **later** (not blocking yet).

## Open

| ID | Question | Status | Blocks | Notes |
| --- | --- | --- | --- | --- |
| Q2 | Single-user device, or multi-user? | owner | State model (Q6) | Owner: "mostly single user", skeptical of making it 100% single user. Tradeoffs explained 2026-12-10. Recommendation in `04-state-model.md`: one owner plus optional extra users and an ephemeral guest; data volume unlocked once at boot. |
| Q4 | Desktop foundation: which compositor library and which UI toolkit, existing or new? | owner | Desktop work | Analysis done in `02-desktop-environment.md`. Recommendation: our own compositor on upstream Smithay; our own thin kit on Masonry, vello_cpu, Parley and AccessKit, conditional on a proof experiment. Runner-up toolkit: Slint. Borrow ideas from Olo, do not fork it. The owner call is stability (Slint) versus ownership (alpha Masonry). Proof experiment started 2026-12-10 to settle the toolkit with evidence: a kit spike in `desktop/kit-spike/` and a compositor spike in `desktop/compositor-spike/`. After D40 the shortlist was reopened: GPUI was excluded only for lacking a CPU renderer, so a third spike in `desktop/kit-spike-gpui/` and a Slint spike in `desktop/kit-spike-slint/` build the same demo for an even comparison. After D41 Slint was dropped (its UI is written in a separate language) and its spike stopped; the candidates are now Xilem on Masonry, GPUI and Dioxus Native, each judged on the D41 and D42 requirements. After D43 a fourth spike in `desktop/react-spike/` tests real React in TypeScript driving a native Rust-rendered tree; it also bears on which Rust stack to pick, since a retained tree with a mutation API suits a React renderer best. |
| Q5 | App model: 100% Flatpak or 100% OCI? | owner | App work, `~/apps/` layout | Analysis done in `03-app-model.md`. Recommendation: Flatpak, one installation per app under `~/apps/<id>/`, shared runtime pool. Runner-up: OCI with a catalog we package ourselves. |
| Q6 | Where does machine-wide and pre-login state live if all config is in `~/config`? | owner | Filesystem layout | Depends on Q2. Analysis done in `04-state-model.md`. Recommendation: a root-owned machine config store on the encrypted volume, shown to the owner as `~/config/system`; `~/config` itself holds only personal settings. This departs from the literal wording of pillar 5, so it needs the owner's agreement. |
| Q7 | Do agents really get unrestricted read-write access to the whole user folder, and with what safeguards (snapshots, network policy)? | owner | Agent manager | Asked 2026-12-10, not yet answered. Recommendation in `05-agent-runtime.md`: read-write to user files with automatic snapshots and undo; no access to `~/apps`, `~/config` or credentials; per-agent network allowlist. |
| Q8 | VM first, or specific real hardware early? Which hardware? | owner | Hardware enablement | Working assumption until answered: VM first on both architectures. |
| Q9 | The image name on GHCR. If the legacy repo published `ghcr.io/rougeos/rouge`, a build from the new repo would collide with that package. | orchestrator | First CI publish | Not yet checked: the orchestrator's token cannot read packages. Publishing stays disabled in the workflow until this is settled. |
| Q10 | With no host terminal, how do we debug the OS during development, and how do users do admin tasks? | later | Vertical slice | Proposal: a debug image variant with a shell that never ships. |
| Q11 | Does "100% Wayland" mean no X11 apps at all, or is XWayland allowed for legacy apps? | owner | Compositor scope, app catalog | 42% of Flathub apps request the X11 socket (`03-app-model.md`). The desktop spec proposes an optional out-of-process XWayland. |
| Q12 | License. | owner | Compositor code reuse, publishing | Owner: "probably open source". GPL-3.0 would allow copying code from niri and cosmic-comp; permissive keeps Olo's MIT code and a wider audience. Until decided, GPL projects are reference only. |
| Q13 | Does "100% OCI" mean OCI as the distribution format (a registry, which Flatpak already supports) or OCI as the runtime (apps run as containers)? | owner | Q5 | If the former, Flatpak from an OCI registry may satisfy both. |
| Q14 | Is a hidden, shared runtime pool under `~/apps/` acceptable, or must every byte of an app sit in its own folder? | owner | `~/apps/` layout | Shared pool is the iOS model. Fully self-contained costs 0.7 to 1.1 GB per app unless the filesystem reflinks. |
| Q15 | App source and policy: all of Flathub, a curated subset, or our own mirror? Are apps needing broad access (whole home, host, host commands) allowed? Are proprietary apps in scope on day one? | owner | Store, catalog | See `03-app-model.md` section 11, questions 3 to 5. |
| Q16 | Are we willing to carry a small Flatpak patch (per-app data directory) and push it upstream? | owner | `~/apps/` layout | Fallback is symlinks, untested. |
| Q17 | Is per-app network policy a v1 requirement? | later | Q5 weighting | Natural with OCI; needs extra work with Flatpak. |
| Q18 | Will there be paid apps or a store business? | later | Catalog strategy | |
| Q19 | How far from Adwaita's geometry should the look go? The closer it stays, the better GNOME apps blend in; libadwaita widget shapes cannot be themed. | owner | Design system, GTK theme | `02-desktop-environment.md` section 6. |
| Q20 | Is a container sharing the host kernel an acceptable default boundary for agents, or are microVMs wanted? | owner | Agent runtime | The vision says "not a VM". Containers do not protect against kernel exploits. |
| Q21 | Default agent network: allowlist with prompts, or open with logging only? | owner | Agent runtime | |
| Q22 | One shared login per harness, or a separate credential per agent environment? | owner | Agent manager | Unverified whether vendor terms allow many parallel agents on one subscription. |
| Q23 | Does the Antigravity GUI app run in agent desktops from the start, or does v1 use the three CLIs only? | owner | Agent desktops scope | Antigravity now ships an app, an IDE and a CLI with a headless mode. |
| Q25 | Boot unlock: TPM plus PIN by default, or TPM only? | owner | State model | |
| Q26 | Contact Olo's author about collaboration or shared components? | owner | None | Suggested by the desktop analysis given the overlap. |
| Q27 | Does v1 ship tested screen-reader support? | later | Toolkit testing | D42 settles that the framework must properly support accessibility. What remains open is how much screen-reader testing v1 itself gets. |
| Q28 | Does v1 need HDR? | later | Compositor library | Smithay has none; wlroots does. |
| Q29 | How do agents use the user's Flatpak apps? `03-app-model.md` has host-run apps pointed at the agent's display; `05-agent-runtime.md` puts the agent's compositor inside its container and keeps agent apps off the host. These conflict. | orchestrator | Agent runtime, app model | To reconcile once Q5 and Q7 are answered. |
| Q31 | Smaller state-model and agent choices: whether reset keeps accounts, whether `~/apps` and `~/config` show in the file manager, journal persistence, snapshot disk budget. | later | State model | `04-state-model.md` and `05-agent-runtime.md`, owner questions. |
| Q33 | Secure Boot for v1: boot through the distro's signed chain, or a fully verified boot with our own keys, which adds a key-enrollment step for every user? | owner | Base choice, state model | Interacts with Q25. |
| Q34 | "Dockerfile-style": must the source of truth be a literal Containerfile, or does any declarative config built in CI with an OCI output qualify? | later | Future base changes | Not blocking now: the chosen base (D9) uses a literal Containerfile. Matters only if a from-source base is revisited. |
| Q35 | Keep SELinux enforcing if the base is Fedora? | later | State model | Adds labelling friction for state under home. |
| Q36 | Release channels: how far behind upstream to ship, and stable plus beta from the start? | later | Build pipeline | |
| Q37 | Revisit a from-source base (freedesktop-sdk with BuildStream, as Bluefin's Dakota does) once two things are known: whether Fedora's binary packages are what blocks bit-for-bit, and whether that route has shipped aarch64 and a full release. | later | Base (D9) | Benefits and costs in `01-base-system.md` section 8. bootc delivery is the same on both, so the base is replaceable. |
| Q38 | Switch the base from Fedora bootc (D9) to a from-source build on freedesktop-sdk with BuildStream, as Bluefin's Dakota does? | research | Base, build pipeline | On 2026-12-10 the owner said they think they prefer the from-source approach, after D9. D9 stands until this is answered. Research and an aarch64 build spike are in `07-from-source-base.md`; the Fedora build slice continues as the comparison. Conflicts to resolve: pillar 2's Dockerfile-style config (Q34), who owns kernel security and Secure Boot signing, and unproven aarch64. |
| Q60 | Does the framework support TypeScript and Rust, or Rust only? The owner wants both, unless pure Rust can give a similar hot-reload experience (D45). Also: the real React library with JSX, or a React-like design? | research | App framework architecture | Every spike measures the time from saving an edit to seeing it, for a styling change, a logic change and a state-shape change, and whether state survives. Working assumption for the TypeScript side: real React with JSX in a Node or Bun process (D44). |

## Decided

| ID | Decision | Date | Source |
| --- | --- | --- | --- |
| D1 | Target both x86_64 and aarch64. | 2026-12-10 | Owner |
| D2 | Rouge is a product for others to install, probably open source. | 2026-12-10 | Owner |
| D3 | Desktop takes inspiration from olo-desktop.com, with a modern style (animations, shadows). It is not based on COSMIC's look; the owner is unconvinced by COSMIC's look and reliability. | 2026-12-10 | Owner |
| D4 | The desktop is agent-first: agents must be able to interact with the UI far more easily than on existing desktops. | 2026-12-10 | Owner |
| D5 | The desktop supports virtual, invisible desktops for agents. | 2026-12-10 | Owner |
| D6 | The agent manager hosts Claude Code, Codex and Antigravity for now. | 2026-12-10 | Owner |
| D7 | Builds run on GitHub (Actions, with GHCR as the registry). OrbStack provides local Linux VMs on the owner's Mac. | 2026-12-10 | Owner |
| D8 | Delegation defaults to Claude 5.5 agents. Codex is the escape hatch: when stuck, not making progress, or wanting a review or a second look. | 2026-12-10 | Owner |
| D9 | The base is Fedora image mode (bootc). We compose our own image from Fedora packages; Fedora supplies packages, kernel, the Secure Boot chain and security fixes. Closes Q3. | 2026-12-10 | Owner |
| D10 | "Reproducible" means all inputs pinned and a hermetic build now, with bit-for-bit identical images as a goal that is measured from the first build. Closes Q1. | 2026-12-10 | Owner |
| D11 | Being "built upon Fedora" is accepted: replace its branding packages, rebase every six months, depend on Red Hat's sponsorship. | 2026-12-10 | Owner |
| D12 | The repository is `rougeos/rouge` (private for now). The previous `rougeos/rouge` was renamed `rougeos/rougelegacy`; the legacy repos are not used. | 2026-12-10 | Owner |
| D13 | Nvidia is supported on day one, with a one-time signing-key enrollment at install for Nvidia users. Closes Q32. | 2026-12-10 | Owner |
| D14 | Boot tests on the Mac use plain QEMU with swtpm, installed with Homebrew. Closes Q30. | 2026-12-10 | Owner |
| D15 | The repository `rougeos/rouge` is public. | 2026-12-10 | Owner |
| D16 | The orchestrator commits and pushes specs. Delegated agents do not commit or push. | 2026-12-10 | Owner |
| D17 | Local builds and boot tests run on the owner's own Mac for now. The remote Rex host is a macOS virtual machine and cannot run OrbStack or accelerated QEMU; a Linux VM on its physical host remains an option later. Closes Q39. | 2026-12-10 | Owner |
| D40 | Rendering is GPU-first. The user's desktop and agent desktops are as GPU-accelerated as possible. CPU rendering is a required fallback, so that the same desktop experience, or a limited single-app version of it, can run for agents on cloud servers with no GPU. Closes Q24. | 2026-12-10 | Owner |
| D41 | The UI framework must give a developer experience as close to React as possible: reactive throughout, UI written in code with no separate UI language, and UI as a function of data. The Elm architecture is acceptable if it is easier. Apps must be able to let a SQLite database drive the UI reactively, with no separate state-management layer, as the owner's existing Studio app does. | 2026-12-10 | Owner |
| D42 | The UI framework must properly support all text and internationalisation, and accessibility. | 2026-12-10 | Owner |
| D43 | Ideally the framework lets app code be written in TypeScript as well as Rust, in the style of React Native: React components driving a native UI, not a webview, with the same reactive architecture. Better developer experience, hot reload above all, is the motive. | 2026-12-10 | Owner |
| D44 | A TypeScript app should be an ordinary Node.js (or Bun) process, with full system APIs and interop, that renders its UI through our Rust framework. React Native's own restricted runtime is what the owner wants to avoid. | 2026-12-10 | Owner |
| D45 | App code should ideally be supported in both TypeScript and Rust. Pure Rust alone is acceptable if it can give a similar hot-reload developer experience. | 2026-12-10 | Owner |
| D46 | Files this project generates on the owner's Mac stay inside the project folder as far as possible (VM images, downloads, caches, build outputs under the gitignored `build/`). Anything that must live elsewhere is listed so it can be removed. UTM is installed for GPU-accelerated Linux VMs. | 2026-12-10 | Owner |
| D47 | If Node proves too heavy, a lighter JavaScript runtime designed for instant start is acceptable. The choice is a measured trade-off between start-up and memory, and system APIs and interop. | 2026-12-10 | Owner |
