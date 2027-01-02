# Desktop environment: technical foundation

Status: **Proposed, awaiting owner decision.** Nothing in this document is decided. It answers open question Q4 in [open-questions.md](open-questions.md). Research date: 2026-12-10.

Sources are linked inline. "Unverified" means I could not confirm a claim from a primary source. Version numbers and dates come from crates.io, GitHub or GitLab release pages, checked on 2026-12-10.

> **Orchestrator note, 2026-12-10: a premise of this analysis has changed.** After it was written, the owner decided that rendering is GPU-first and that CPU rendering is only a required fallback, so the same experience can run for agents on cloud servers with no GPU (D40 in [open-questions.md](open-questions.md)). Section 3 ranks toolkits on the opposite assumption, that software rendering dominates. In particular GPUI was excluded only for lacking a CPU renderer. The owner then added framework requirements (D41, D42): a React-like, reactive developer experience with UI written in code and no separate UI language, a SQLite database able to drive the UI directly, and full text, internationalisation and accessibility support. That rules out Slint, whose UI is written in its own language. The toolkit recommendation is therefore suspended until spikes that build the same demo report on the remaining candidates: Xilem on Masonry (`desktop/kit-spike/`), GPUI (`desktop/kit-spike-gpui/`) and Dioxus Native (`desktop/kit-spike-dioxus/`). The compositor, agent-interface and agent-desktop sections are unaffected, except that agent desktops prefer a real GPU when one exists.

## Terms used

- **Compositor**: on Wayland, the compositor is the display server. It owns the screen, draws every window, routes input and implements the Wayland protocols that apps speak.
- **Smithay**: a Rust library for building Wayland compositors. Every serious Rust compositor (niri, COSMIC's cosmic-comp, Olo) is built on it.
- **wlroots**: the equivalent C library, used by Sway and many others.
- **Toolkit**: the library apps use to draw widgets, lay them out, shape text and handle input (GTK and Qt are toolkits).
- **Layer shell** (`wlr-layer-shell`): the Wayland protocol that panels, docks, launchers and wallpapers use to sit at a fixed layer of the screen.
- **Software rendering**: drawing pixels on the CPU with no GPU. On Linux this is done by a CPU rasteriser in the toolkit (tiny-skia, vello_cpu, Skia's raster backend, pixman) or by Mesa's CPU emulations of GPU APIs: **llvmpipe** for OpenGL and **lavapipe** for Vulkan.
- **Accessibility tree**: the tree of controls (role, name, value, state, position) a toolkit exposes for screen readers. **AT-SPI** is the Linux D-Bus protocol for it. **AccessKit** is a Rust library that builds such trees and translates them to AT-SPI and to the Windows and macOS equivalents.
- **libei / EIS**: the freedesktop library and protocol for injecting emulated input into a Wayland compositor. **reis** is its pure-Rust implementation.
- **Portal** (xdg-desktop-portal): the D-Bus services apps, sandboxed ones especially, use to ask the desktop for things: settings such as dark mode, screen capture, remote control, file pickers.
- **XWayland**: the X11 server that runs X11 apps inside a Wayland session.

## 1. Summary

**Recommended stack**

| Layer | Recommendation |
| --- | --- |
| Compositor | Our own compositor on **upstream Smithay** (MIT), pinned to a git revision. Not a fork of niri, cosmic-comp or Olo. Read niri as a reference design and lift specific MIT modules from Olo with attribution. |
| Shell and first-party apps toolkit | Our own kit (design system, widgets, app framework) on **Linebender's stack**: **Masonry** for the widget tree, **vello_cpu** for drawing on the CPU, **Parley** for text, **AccessKit** for the semantic tree, and smithay-client-toolkit for Wayland and layer shell. This depends on the proof experiment in section 8 passing. |
| Agent interface | **AccessKit as the single semantic schema.** First-party apps push AccessKit trees (with mandatory stable ids) to the compositor. The compositor bridges GTK and Qt apps from AT-SPI and Chromium apps from its accessibility tree. It exposes one tree per desktop, with actions and events, through a CLI and an MCP server. Synthetic input through EIS and screenshots stay as fallbacks. |
| Agent desktops | **One headless compositor process per agent**, from the same binary, rendering on the CPU (pixman, or GLES on llvmpipe). Each has its own Wayland socket, D-Bus session bus, cgroup and EIS input context. The agent manager app shows it live through a capture stream and lets the user take over. |
| Third-party apps | A GTK3 theme, a GTK4 and libadwaita stylesheet built on CSS variables, a Qt platform theme plugin, icon and cursor themes, and our own portal backend serving the Settings keys GTK actually reads. |

**Runner-up:** the same compositor and agent design with **Slint 1.19** as the toolkit, using its CPU-only Skia renderer and a custom Wayland platform backend for layer shell. Slint is far more mature, ships a 1.x stable API, has a company behind it, and already has an MCP server that exposes its accessibility tree. It loses because its built-in software renderer only handles Western scripts and has no layer shell. Its declarative `.slint` language is also a second language that AI coding agents know less well than plain Rust. Section 3 has the full comparison.

**What would flip the toolkit choice to Slint:**

- The proof experiment shows Masonry's text editing or IME too immature to build on within weeks rather than months.
- Masonry's churn costs more than a few days per upstream release.
- The owner values a stable API and outside app developers more than owning the whole stack.

GPUI drops out because it has no CPU renderer. iced and libcosmic drop out because upstream iced has no accessibility, libcosmic is coupled to COSMIC, and tiny-skia is slow on ARM. "Write everything from scratch" drops out because the Linebender parts already are the from-scratch toolkit's lower half, free and permissively licensed.

**Olo:** borrow ideas and specific MIT code, do not fork it. Olo is the closest existing thing to this project, and its agent design (named control trees, headless per-agent desktops, live watch and take-over, action history) is the best prior art I found. Forking it would mean adopting about 1.1 million lines of Rust written in six and a half weeks by one person with coding agents, with:

- a Smithay fork that never syncs with upstream,
- an installer, updater and docs built around Fedora,
- a hard GPU requirement on the main desktop,
- a toolkit with no AT-SPI output,
- a BeOS look built into the kit's drawing primitives.

Section 2.5 has the details.

## 2. Compositor

### 2.1 Options

| Option | Latest release | License | Who maintains it | Fit |
| --- | --- | --- | --- | --- |
| **Smithay directly** | 0.7.0 on crates.io, 2025-06-24 ([crates.io](https://crates.io/crates/smithay)). Active on master through 2026-12-09 ([commits](https://github.com/Smithay/smithay/commits/master)); niri and cosmic-comp both pin git revisions. | MIT | Several maintainers. System76 engineers (Drakulix, ids1024) do the largest share. | **Recommended.** Permissive, Rust, everyone's foundation. |
| **Fork niri** | v26.04, 2026-04-25 ([release](https://github.com/niri-wm/niri/releases/tag/v26.04)) | GPL-3.0 | Effectively one person: YaLTeR has about 2,600 commits; the next human contributor has about 32. | Strong code and the best animations, but GPL-3.0, a scrolling-tiling design, and bus factor 1. |
| **Fork cosmic-comp** | epoch-1.12.0, 2026-11-20 ([repo](https://github.com/pop-os/cosmic-comp)) | GPL-3.0 | System76, concentrated in two engineers; 1,100+ open issues and PRs | Most complete protocol and portal coverage (it has RemoteDesktop via EIS), but GPL-3.0, tied to COSMIC's settings and shell, and the owner is unconvinced by COSMIC's reliability. |
| **Fork Olo's app_server** | Daily releases ([releases](https://github.com/benmyles/olo/releases)) | MIT | One person | See 2.5. |
| **wlroots through Rust bindings** | wlroots 0.20.2, 2026-07-07 ([releases](https://gitlab.freedesktop.org/wlroots/wlroots/-/releases)); `wlroots-rs` archived since 2019 ([repo](https://github.com/swaywm/wlroots-rs)) | MIT | wlroots is healthy; the Rust bindings are dead | We would maintain unsafe FFI against an API that breaks every release. |
| Louvre (C++), Mir (C++), KWin | Louvre v2.18.1, 2025-05; Mir 2.32.0, 2026-12-03; KWin 6.8.4 | LGPL-2.1 / GPL / GPL-2+ | Louvre bus factor 1; Mir by Canonical; KWin by KDE | Not Rust. KWin is not built to be embedded. |

### 2.2 Feature coverage

Per Smithay's [`src/wayland`](https://github.com/Smithay/smithay/tree/master/src/wayland) modules and niri's and cosmic-comp's handlers at their December 2026 heads:

| Feature | Smithay | niri | cosmic-comp | Olo |
| --- | --- | --- | --- | --- |
| Multi-GPU | `GpuManager` / `MultiRenderer` | Yes | Yes | Yes (per-display GPU, discrete GPU kept asleep) |
| Fractional scaling (`wp-fractional-scale-v1`) | Yes | Yes | Yes | Yes |
| HDR / color management (`wp-color-management-v1`) | **No** (PRs [#982](https://github.com/Smithay/smithay/pull/982), [#1143](https://github.com/Smithay/smithay/pull/1143) open since 2023) | No | No ([#1384](https://github.com/pop-os/cosmic-comp/issues/1384) open) | Partial, its own code in its fork (`color_management.rs`) |
| VRR | DRM-level | Yes | Yes | Yes |
| XWayland | Built-in X11 window manager | Through xwayland-satellite, v0.8.3, MPL-2.0 ([releases](https://github.com/Supreeeme/xwayland-satellite/releases)) | In-process | **None**: deliberately compiled out |
| Session lock, layer shell, text-input-v3 / input-method-v2 | Yes | Yes | Yes | Yes |
| Screen capture (`ext-image-copy-capture-v1`) | Yes | Yes | Yes | Own capture and portal |
| Portal ScreenCast / RemoteDesktop | Not Smithay's job | ScreenCast only, through xdg-desktop-portal-gnome | Both, through its own portal; EIS merged 2026-08 ([PR #2442](https://github.com/pop-os/cosmic-comp/pull/2442)) | Both, through its own portal (`apps/portal`) |
| Explicit sync | Yes | No ([#843](https://github.com/niri-wm/niri/issues/843)) | Yes | Mentioned in its docs (unverified) |
| Tearing control | No ([PR #1325](https://github.com/Smithay/smithay/pull/1325) open) | No | No | Unverified |
| Session management (`xdg-session-management`, wayland-protocols 1.48, ~2026-04) | No | No | No | No |
| Blur (`ext-background-effect`) | Yes | Yes, since 26.04 | Yes, since 2026-07 ([PR #2179](https://github.com/pop-os/cosmic-comp/pull/2179)) | Not found |
| Vulkan renderer | Early draft only ([PR #2165](https://github.com/Smithay/smithay/pull/2165)) | No | No | No |

**Gaps across the whole Smithay family:** HDR/color management, tearing control, session management and a production Vulkan renderer. wlroots 0.20 has color management and a Vulkan renderer ([0.20.0 notes](https://gitlab.freedesktop.org/wlroots/wlroots/-/releases/0.20.0)). That is the main thing Rust gives up today. I judge it acceptable for a first version: HDR matters for video and games, not for the agent-first desktop described in the vision.

**XWayland (decided, D118):** X11 apps are allowed through an optional XWayland that runs as a separate process. The cheapest path is xwayland-satellite, as niri uses. That keeps X11 code out of the compositor and lets it be removed later. xwayland-satellite is MPL-2.0; it runs as its own program, so that licence does not reach our code.

### 2.3 Reliability

- **niri** describes itself as "stable for day-to-day use" ([README](https://github.com/niri-wm/niri)), and enthusiast reviews through 2026 agree ([LWN](https://lwn.net/Articles/1025866)). I found no independent crash data. There has been no release in 7.5 months.
- **cosmic-comp** shipped Epoch 1 in December 2025 with freezes reported on older Nvidia hardware ([The Register](https://www.theregister.com/2025/12/22/popos_2404_cosmic_epoch_1/)). Point releases through 2026 were largely stability work:
  - 1.1: slowdowns in long sessions ([Phoronix](https://phoronix.com/news/COSMIC-Epoch-1.1)).
  - 1.4: compositor fixes ([report](https://www.linuxcompatible.org/story/system76-releases-cosmic-epoch-140-with-stability-fixes-and-compositor-updates/)).
  - 1.5: a GPU reset no longer logs the user out ([report](https://ubuntuhandbook.org/index.php/2026/07/cosmic-1-5-0-released-with-improved-multi-monitor-hybrid-gpu-support/)).

  A video-memory leak issue is still open ([#1179](https://github.com/pop-os/cosmic-comp/issues/1179)). This fits the owner's doubts. It also says that a Smithay compositor reaches daily-driver quality only after a year of hardware-specific fixing, whoever writes it.
- **Smithay's renderers:** the GLES renderer is the production path for everyone. A pixman (CPU) renderer exists and is on by default, but no major compositor uses it as its main output path. cosmic-comp falls back to llvmpipe through EGL when there is no GPU ([kms/mod.rs](https://github.com/pop-os/cosmic-comp/blob/master/src/backend/kms/mod.rs)), and so does Olo.

### 2.4 Effects: animations, shadows, blur

- **niri** has spring- and easing-based animations with user-supplied GLSL shaders for open, close and resize ([wiki](https://github.com/niri-wm/niri/blob/main/docs/wiki/Configuration:-Animations.md)), plus shadows and, since 26.04, blur ([wiki](https://github.com/niri-wm/niri/blob/main/docs/wiki/Window-Effects.md)).
- **cosmic-comp** added rounded corners and shadows in January 2026 ([PR #1871](https://github.com/pop-os/cosmic-comp/pull/1871)). Its blur needed "invasive changes to smithay's public api and damage-tracking", which are now upstream in Smithay ([PR #2179](https://github.com/pop-os/cosmic-comp/pull/2179)).
- Both prove that Smithay's GLES renderer can carry the look the owner wants. Both also show it is real work: damage tracking for blur is the hard part.
- Software rendering affects effects: a blur on every frame is expensive on the CPU. Agent desktops should draw shadows from cached, pre-blurred pieces (as Olo's `shell/shadow.rs` does) and use no live background blur.

### 2.5 Olo, examined

I read the repository at its 2026-12-10 head ([github.com/benmyles/olo](https://github.com/benmyles/olo)), its [site](https://olo-desktop.com/), its manual (`website/assets/manual.md`, the source of [manual.html](https://olo-desktop.com/assets/manual.html)), `docs/OLO-BOOK.md`, `docs/HACKING.md` and `docs/BRAND.md`.

**What it is**

| | |
| --- | --- |
| History | The first commit, "Import Anvil as the app_server baseline", is dated 2026-10-26; the repo has about 3,100 commits through 2026-12-10. All but about ten are by its author ([contributors](https://github.com/benmyles/olo/graphs/contributors)). The project was earlier called Tabula. |
| Size | About **1.1 million lines** of Rust outside `vendor/` and its Smithay fork, which adds 113,000 more: the compositor 63,000; the toolkit 108,000 for the interface kit and 53,000 for the widget kit; the apps 432,000. `docs/HACKING.md` alone is 46,000 lines. There are about 5,000 `#[test]` functions. |
| Apps | About 60 programs. They include a mail client, Slack, Telegram, AirPlay and AirPods support, a phone link, a password manager with a 1Password-compatible `op`, kernel modules, a disk backup tool and an installer. |
| License | MIT for the workspace. The interface kit is Apache-2.0, because its lower half came from GPUI. |
| Requirements | Fedora Workstation 44+, x86_64 for the released build (aarch64 from source only). A GPU with 3D is required: "Olo doesn't fall back to drawing in software as GNOME does" (README). |
| How it is built | Written with coding agents. `CLAUDE.md` and `AGENTS.md` (758 lines each) set the house rules: "agent-first, as much as people-first", "fast and light", pixel-perfect at 1×, 1.5× and 2×, and a writing style. |

**Compositor (`crates/app_server`).** It started from Smithay's example compositor, Anvil, and runs on a **fork of Smithay 0.7.0 that is "Olo's own now: changed as Olo needs, never synced with upstream"** (`smithay/README.md`). XWayland is compiled out. Its feature coverage is broad: multi-GPU, VRR, fractional scaling, its own portal, screen recording and remote control, seven tiling layouts. It also draws shadows, springs, glides and the yellow tabs.

**Toolkit (`crates/interface`, `crates/kit`).** It is retained-mode and models BeOS: one thread (a "looper") per window, views that react to messages, a display thread that keeps animating while app threads work. Its lower half (the Wayland client, text, scene and GPU renderer) began as **GPUI 0.2.2**. GPUI was removed on 2026-11-11, and the rules say "never bring it back". The pieces underneath:
- **Rendering:** Vulkan through `blade-graphics`.
- **Text:** HarfRust plus skrifa.
- **Layout:** Taffy (flexbox).
- **Vector outlines:** vello_cpu.

It has **no AccessKit or AT-SPI output**. Its nodes borrow AccessKit's role names, but the tree only reaches Olo's own agent tooling over Olo's private IPC. On a headless desktop it draws through lavapipe.

**Control tree for agents.** Every kit view records a node: role, name, value, bounds, enabled, focused, checked, selected (`crates/interface/src/agent.rs`). The compositor collects each kit app's tree, offsets it to screen coordinates and serves it via `olo-screen tree`. Agents then call `click --name Save`, `type`, `key Cmd+S`, `invoke` (menu commands), `wait --text`. Other apps are covered two ways:
- **GTK and Qt** are bridged from AT-SPI (`atspi.rs`). It locates each app's accessibility connection by process id, gives each query 1.5 s, and reuses AccessKit role names.
- **Chrome** is covered by a browser extension that walks the DOM's accessibility view, iframes included.

**Nodes have no stable id.** Agents address controls by role and name.

**Agent Screens (`apps/screen`).** `olo-screen start` launches a full second Olo session in headless mode: its own compositor process, Deskbar, focus and pointer. Each screen also gets:
- **Its own D-Bus session bus.** Without it, a GTK app started on the agent's screen found the user's running copy and opened its window on the user's display, and portal dialogs and notifications showed there too. This is a lesson worth keeping.
- **The user's HOME,** with no lock screen and no sound.
- **An action history in JSONL,** plus a tile-based frame recorder that can scrub back and export MP4.

The user can watch a screen live and take control with ⌘K. Agent input never moves the user's pointer. The user can move windows between their desktop and an agent's: the app reopens the window on the other side with its state.

The headless compositor runs on the GPU by default, so windows can move between screens with their GPU buffers. It falls back to llvmpipe and lavapipe when there is no GPU or when asked (`crates/app_server/src/headless.rs`). The docs report a measured idle agent screen at 0.1% of a core and 8 wake-ups a second on release builds. Agents themselves run unsandboxed: the agent supervisor's init has "no sandbox, no privilege drop, no path limits" (HACKING.md, "Olo Agent Armada").

**Look.** I viewed the manual's 1280-pixel desktop screenshot (`website/assets/img/desktop-1280.webp`). It shows square windows with small yellow title tabs, per-window menu bars, bevelled controls, a dense 12-point Noto Sans UI, and a Deskbar column at top right. Shadows are small (6 px blur). The site lists five "looks": Classic, Platinum, BeOS, AmigaOS and Aqua, each with its own frames and icons, and 23 colour schemes. The kit's `style` module is described as "BeOS's drawing primitives on whole device pixels": bevels, insets, sunken and raised edges. Spacing comes from fixed BeOS-derived metrics.

**Assessment of forking it**

| Factor | Finding |
| --- | --- |
| Overlap with our goals | Very high on the agent side: tree, agent desktops, watch and take-over, agent manager. High on the compositor. Low on the look. Its app scope (mail, chat clients, phone, kernel modules) is far wider than this project wants. |
| Code quality | The code I sampled is careful and heavily commented, and comes with tests and measurement tools. The scale is the problem: about 1.1M lines in 6.5 weeks is more than any one person can have reviewed line by line. It is formatted at 200-column width, and its comments and docs are written in an idiosyncratic house prose. Taking it over means owning code we did not review. |
| Bus factor | 1. Most of the code was written by agents under one person's direction. |
| Upstream | Its Smithay fork never merges upstream, so every Smithay fix and new protocol would be ours to port. |
| Fedora coupling | Deep: the installer uses PackageKit and dnf, `OS Updates` drives dnf, and it ships kernel modules and Fedora-specific session setup. It assumes a mutable Fedora host, which conflicts with an immutable OCI-built base. |
| GPU coupling | The main desktop requires a GPU, and the kit renders only through Vulkan, using lavapipe on the CPU. Lavapipe is a GPU emulation, which is slower and heavier than a native CPU rasteriser. |
| Accessibility | Kit apps are invisible to screen readers. The agent tree is private and has no stable ids. |
| Restyling to modern | The palette, metrics and frames are centralised, and Olo already switches between five looks, so window frames are themeable. A modern look still means redrawing every kit widget (its `style` primitives are bevel-based), adding larger and softer shadows, rounded corners and blur to the compositor, and relaxing the whole-device-pixel rule that the house style enforces. That reaches most of the 108k-line interface kit and 53k-line widget kit, and touches every app that paints its own controls. |

**Recommendation: borrow, do not fork.**

Worth taking, as designs:
- `olo-screen`'s command set (tree, click by name, type, key, invoke menu, wait for text).
- A D-Bus session bus per agent desktop.
- An action history with a damage-driven frame recorder.
- Take-over with agent input locked out.
- The AT-SPI bridge's per-query timeout and role mapping.
- The Chrome extension approach for web content.
- Its "idle costs nothing" measurements.

Worth taking as code, under MIT with attribution, after review: small self-contained modules such as the headless backend's renderer selection and the shadow cache. Do not take its Smithay fork or its toolkit.

It may be worth the owner contacting Olo's author. The overlap is large, and an exchange of ideas, or upstream contributions to shared pieces such as an AT-SPI bridge crate, costs little.

### 2.6 Compositor recommendation

Build our own compositor on upstream Smithay at a pinned git revision.

- **Why not a fork:** niri and cosmic-comp are GPL-3.0, and the project is MIT (D122), so their code cannot be copied. Olo's app_server is MIT but sits on a diverged private fork of Smithay.
- **What to read:** niri's architecture (render-element pipeline, animation system, headless backend) as reference only. Read it; do not copy it (D122).
- **What to write ourselves:**
  - the per-agent headless mode (section 5);
  - a portal backend with Settings, ScreenCast, RemoteDesktop via EIS, and Screenshot (reuse xdg-desktop-portal-gtk for the file chooser at first);
  - shadows, rounded corners and animations in the GLES renderer.
- **Accept for v1:** no HDR and no tearing control.

### 2.7 The desktop's own processes (D236, 2026-12-23)

The desktop is two processes and the apps:

- **The compositor** also draws the wallpaper, as a plain picture (T810). It starts the shell's program and starts it again when it ends.
- **The shell's program**, `desktop/apps/shell` (`com.rougeos.Shell`), holds every part of the desktop's interface: the menu bar today; the dock, the notifications, the overlays and the launcher as they are built. A part keeps its own folder and exports one component; the program is the list of them.
- **Files** is an app of its own. Its process also holds the file dialogs, the copy windows and Quick Look.
- **The lock screen** is not in the shell's program. It is a piece of the session's security.

One program and not five because of memory: five parts took 276 MB as one program and 826 MB as five, measured on the build machine (T808).

What keeps one part from harming the others:

- An error while a part draws stops at that part. It is mounted again, and left out after a few failures in a row.
- An error in a timer or a promise is written to the log, and everything goes on.
- When the program itself dies, all its parts go and come back together. The windows do not move meanwhile, since the space of the bar stays kept (D86).
- No part does slow work on the thread that they share.

The design is [kit/docs/proposals/desktop-program.md](../kit/docs/proposals/desktop-program.md).

### 2.8 What the desktop gives every app by itself

An app starts with no permission ([D184](../decisions/D184-app-permissions-start-from-block-everything.md)), and the owner rules on each thing that every app gets. The first list is [D240](../decisions/D240-what-every-app-may-do-on-the-desktop.md). Ruled since then:

- **What was copied:** only within five seconds of a key or a click in that app, the click that brings its window to the front included ([D247](../decisions/D247-an-app-gets-what-was-copied-only-after-a-press.md); being built, T781).
- **Its dialogs** stay above its windows, and it may lend a window of its own to the system's Open and Save dialogs ([D246](../decisions/D246-every-app-may-say-a-window-is-a-dialog.md)).
- **Its menus** may fade as they close; the desktop draws that ([D244](../decisions/D244-every-app-may-have-its-menus-fade.md)).
- **Its windows** open where they were, always where they can be reached ([D245](../decisions/D245-a-window-opened-again-is-where-it-was.md)).
- **Its windows open and close with the standard motion** ([D254](../decisions/D254-a-window-opens-and-closes-with-the-standard-motion.md), 2026-12-27, T1116): from 96% of the size and transparent in a quarter of a second, and back in a fifth. An app does nothing for it, and does not animate its own window then.

The list the compositor goes by, one line for each protocol, is `desktop/compositor/src/globals.rs`.

## 3. UI toolkit for the shell and first-party apps

### 3.1 Why software rendering dominates the choice

Every first-party app will also run, many times over, inside agent desktops with no GPU. A toolkit whose only path is GPU rendering (GPUI, Makepad, Slint's Vello renderer) would run there through lavapipe or llvmpipe. Those emulate a whole GPU pipeline on the CPU, which is far slower and uses more memory than a rasteriser designed for the CPU. Zed, GPUI's main user, states it "requires a GPU" ([zed.dev](https://zed.dev/docs/linux)).

The CPU rasterisers that matter:
- **vello_cpu** (0.5.0, 2026-12-07): "broadly usable, with a reasonably complete imaging model and competitive performance", with SIMD and a multithreaded mode ([releases](https://github.com/linebender/vello/releases)). In Linebender's July 2025 benchmark on an Apple M1 it was second only to Blend2D and often ahead of Skia and Cairo ([blog](https://linebender.org/blog/tmil-19/)).
- **tiny-skia**: 20–100% slower than Skia on x86-64 and **100–300% slower on ARM**, per its own README ([repo](https://github.com/linebender/tiny-skia)). That matters for aarch64.
- **Skia's raster backend**: excellent, but a large C++ dependency.

### 3.2 Comparison

| Toolkit | Latest (date) | License | CPU rendering | Modern look (shadow / blur / rounded / animation) | Text and IME | Accessibility | Layer shell | API stability, governance |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **Masonry / Xilem** (Linebender) | 0.5.0 (2026-12-03) ([releases](https://github.com/linebender/xilem/releases)) | Apache-2.0 | vello_cpu, via the `imaging` abstraction (April 2026, [blog](https://linebender.org/blog/tmil-25/)). The 0.5 notes only mention it in the test harness, so app windows on vello_cpu are **unverified** in a release. | vello_cpu has blur and fast blurred rounded rects / yes / yes / no animation framework found | Parley 0.14: full shaping and bidi. IME through `ui-events`. | **AccessKit built in from the start** | Not provided. It is moving off winit, which helps a custom host. | Alpha; "major breaking changes" expected. Two core developers employed at Canva. |
| **Slint** | 1.19.1 (2026-11-24) | GPL-3.0, royalty-free 2.0, or commercial | Built-in software renderer (mature, dirty-region) **"limited to western scripts"**, no inner shadows ([docs](https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backends_and_renderers/)). New CPU-only Skia build in 1.19 ([blog](https://slint.dev/blog/slint-1.19-released)). | Yes / backdrop blur on Skia and FemtoVG / yes / springs since 1.18 | Skia: full. Software renderer: Western only. IME through winit. | AccessKit through its winit backend. MCP server exposing the tree, input and screenshots since 1.17 ([blog](https://slint.dev/blog/slint-1.17-released)). | Not upstream, blocked on winit ([discussion](https://github.com/slint-ui/slint/discussions/1765)). Third-party crates are AGPL or GPL. | Stable 1.x, company-backed, release every 2–3 months |
| **iced** | 0.14.0 (2025-12-07), no release in 12 months | MIT | tiny-skia fallback | Shadows, rounded corners, animation API in 0.14 / no blur found | cosmic-text; input methods in 0.14 | **None upstream**: [#552](https://github.com/iced-rs/iced/issues/552) open since 2020 | `iced_layershell` (third party) | 0.x churn, essentially one lead maintainer |
| **libcosmic** | git only | MPL-2.0 | softbuffer plus tiny-skia | As iced; themeable but COSMIC-shaped | cosmic-text | "Experimental" a11y feature | Yes (COSMIC's panels) | Follows System76's needs and its iced fork |
| **GPUI** (Zed) | 0.3.0 (2026-12-09), now a standalone repo ([crates.io](https://crates.io/crates/gpui), [repo](https://github.com/zed-industries/gpui)) | Apache-2.0 | **None**: wgpu only, so lavapipe at best | Shadows, rounded corners, animation / blur unverified | text-input-v3 implemented | AccessKit re-exported in 0.3 ([docs.rs](https://docs.rs/gpui/0.3.0/gpui/)); Zed itself sets little a11y data | Yes, a `layer_shell` module | Pre-1.0, driven by Zed's needs. Olo used it and then removed it. |
| **egui** | 0.38.0 (2026-12-01) | MIT / Apache | Third-party backend at 0.0.x only | Basic shadows, rounding / no blur | skrifa plus vello_cpu glyphs; non-Latin scripts since 0.37 | **Excellent** AccessKit coverage, plus `egui_mcp` for agents | Not first-party | Immediate mode fits an animated, polished shell poorly. Good for internal tools. |
| **Freya** | 0.5.4; 0.6 alpha (2026-12-06) | MIT | Skia; CPU raster unverified | Yes on all four | Skia | AccessKit | Not mentioned | One maintainer |
| **Dioxus Native / Blitz** | 0.7.10; Blitz "beta… still many bugs" ([repo](https://github.com/DioxusLabs/blitz)) | MIT / Apache | **vello_cpu** via AnyRender | CSS coverage of shadow, blur and transitions unverified | Parley | Optional AccessKit | Not mentioned | Beta. HTML and CSS are what AI agents know best. |
| **Floem** (Lapce) | crates.io 0.2.0 (2024); active on git | MIT | tiny-skia fallback | Unverified | Unverified | Not mentioned | Not mentioned | Git dependency only |
| **Vizia** | 0.4.0 (2026-04-23) | MIT | Skia (CPU unverified) | Animations | Skia | AccessKit | Not mentioned | Small; audio-plugin focus |
| **Makepad** | 1.0.0 (2025-05-13) | MIT / Apache | **GPU only** | Shaders | Own | **None** | Not mentioned | Disqualified for this use |
| **Write a new one** | — | Ours | Our choice (vello_cpu) | Ours | Parley | AccessKit | smithay-client-toolkit | See 3.3 |

Shared building blocks, all current on crates.io:

| Crate | Purpose | Version |
| --- | --- | --- |
| accesskit | Accessibility tree | 0.25.2 |
| accesskit_unix | AT-SPI adapter | 0.24.2, 2026-12-06 |
| parley | Text layout | 0.14.0 |
| taffy | Layout | 0.16.1 |
| smithay-client-toolkit | Wayland client and layer shell | 0.21.1 |
| reis | EIS input | 0.7.1 |

### 3.3 The cost of writing a new toolkit, honestly

A toolkit is much more than drawing rectangles:

- **Text:** shaping, bidirectional text, line breaking, font fallback, emoji, and a rich-text editor with IME support (Wayland's text-input-v3).
- **Layout and change tracking:** layout, plus redrawing only what changed (damage tracking).
- **Interaction:** focus and keyboard navigation, scrolling with momentum, virtualised lists and tables, drag and drop, clipboard.
- **Accessibility:** a correct tree with every role and action.
- **Platform:** multi-window and popups, fractional scaling, and theming.

The parts that are hard research problems (text, rasterisation, accessibility protocol, layout) exist as maintained Rust crates. Assembling them into a polished toolkit for about 20 apps is still, by conventional estimates, several person-years. The toolkit research thread estimated 1.5–2 person-years for a minimal shell toolkit and 5–8 for a polished one. That is an estimate, not a measurement.

Olo is a counterpoint. One developer directing coding agents built a GPUI-derived kit, removed GPUI, and shipped about 60 programs on it in six and a half weeks. So agent-driven development compresses the calendar dramatically. It does not compress the review burden, and Olo shows what you get without it: a very large codebase with no AT-SPI output and one person who understands it.

The cost of owning a toolkit is less the first version than the years after it: IME bugs, accessibility gaps, every new Wayland protocol. That is why the recommendation is a **thin layer of our own on top of Linebender's crates**, not a from-scratch toolkit.

### 3.4 Toolkit recommendation

**Primary: our own kit on Masonry, vello_cpu, Parley and AccessKit, hosted on smithay-client-toolkit.**

- **CPU rendering:** vello_cpu is the best CPU rasteriser in Rust and has blur and fast blurred rounded rectangles, the two effects a modern look needs most.
- **Agent tree for free:** accessibility is built into Masonry, so every widget carries an AccessKit node. The agent tree comes from the toolkit at no extra cost, and the same tree serves screen readers through accesskit_unix.
- **Plain Rust:** coding agents are better at plain Rust than at a custom DSL. Masonry's small training corpus is offset by our own kit's documentation: Olo's 1,500-line "Book" written for agents is a good model.
- **License:** Apache-2.0 everywhere, so we can vendor and patch when Linebender's pace and ours differ.
- **What we write:**
  - the design system and widgets;
  - a layer-shell host;
  - an animation layer (Masonry has none worth relying on);
  - rich-text editing beyond Masonry's basics.
- **Risk:** Masonry is alpha. The mitigation is section 8's proof, and pinning plus vendoring.

**Runner-up: Slint 1.19** with its CPU-only Skia renderer, through a custom platform backend on smithay-client-toolkit for layer shell.

- **For it:** the most mature option, a stable API, and an MCP tree server already built.
- **Against it:**
  - Its own software renderer cannot do non-Western scripts, so Skia, a large C++ dependency, is mandatory.
  - Its AccessKit integration lives in the winit backend we would replace, so we would wire it ourselves. That is unverified effort.
  - Outside developers using the royalty-free license take on its terms. I recall an attribution requirement; unverified, so read the license before choosing.

**Not recommended:**
- **GPUI:** no CPU renderer.
- **iced / libcosmic:** no upstream accessibility, slow on ARM, and COSMIC's direction.
- **egui:** immediate mode does not suit an animated, polished shell.
- **Makepad:** no accessibility.
- **Freya, Floem, Vizia:** single-maintainer or unreleased.
- **Dioxus Native:** worth re-checking in 2027; its HTML and CSS model is the easiest for agents to write.

## 4. Agent-first UI

### 4.1 How agents drive GUIs today

| Approach | Examples | Strengths | Failure modes |
| --- | --- | --- | --- |
| Screenshot plus coordinates | Anthropic's computer-use toolset ([docs](https://platform.claude.com/docs/en/agents-and-tools/tool-use/computer-use-tool)); OpenAI's GPT-5.4 computer use; Gemini 3 computer use ([docs](https://ai.google.dev/gemini-api/docs/computer-use)) | Works on any pixels. Top models report 80–86% on OSWorld-Verified, nearly all lab-reported ([aggregator](https://benchlm.ai/md/benchmarks/osworld-verified.md)); the human baseline is about 72%. | Coordinate scaling mistakes; small targets; dropdowns and scrollbars; assuming success without checking; prompt injection from screen content; 1,000–1,800 tokens per screenshot (Anthropic docs); slow. |
| OS accessibility trees | Windows UI Automation (UIA) via Windows-MCP ([repo](https://github.com/CursorTouch/Windows-MCP)); macOS AX via MCP servers ([MacOS-MCP](https://github.com/CursorTouch/MacOS-MCP)); Linux AT-SPI via linux-desktop-mcp, kwin-mcp | Structured, cheap, precise when present | Incomplete for custom or canvas widgets. Ids missing or unstable: UIA's `AutomationId` is "not guaranteed to be stable across releases" ([MS docs](https://learn.microsoft.com/en-us/dotnet/framework/ui-automation/use-the-automationid-property)). Deep nesting. AT-SPI is chatty and blocking, and on Wayland apps cannot report screen positions ([at-spi2-core #72](https://gitlab.gnome.org/GNOME/at-spi2-core/-/issues/72)) or synthesise pointer input. |
| Hybrids | Microsoft UFO² combines UIA with vision and prefers app-native APIs ([paper](https://arxiv.org/abs/2504.14603)) | Covers each method's gaps | Complexity |
| Browser DOM and accessibility snapshots | Playwright MCP's ARIA snapshots with element refs ([docs](https://playwright.dev/mcp/snapshots)); Chrome DevTools MCP `take_snapshot` with uids ([reference](https://github.com/ChromeDevTools/chrome-devtools-mcp/blob/main/docs/tool-reference.md)) | The best-working structured case today | Refs go stale after any change; canvas content is invisible |
| App-declared actions | Windows' on-device agent registry, where apps ship MCP "agent connectors" run under a separate agent account ([MS Learn](https://learn.microsoft.com/en-us/windows/ai/mcp/overview)); Apple App Intents ([WWDC26](https://developer.apple.com/videos/play/wwdc2026/240/)); Android AppFunctions plus a UI-automation framework with a user "live view" ([blog](https://android-developers.googleblog.com/2026/02/the-intelligent-os-making-ai-agents.html)) | Reliable, semantic | Only what developers chose to expose |
| Olo | Named control tree in screen coordinates, act by name, AT-SPI and Chrome bridges (section 2.5) | Uniform across its own apps; agents never touch the user's pointer | No stable ids; private protocol; its own apps are invisible to screen readers |

The industry is converging on a hybrid:
- a tree for structure,
- stable ids for targeting,
- app-declared actions where they exist,
- screenshots for whatever the tree misses.

**On Linux, the compositor is the one party that can fix AT-SPI's Wayland gaps.** It knows where every window is, can translate window-relative positions to screen positions, and can inject input. GNOME's "Newton" project proposed pushing AccessKit trees from apps to the compositor over Wayland ([GNOME a11y blog, June 2024](https://blogs.gnome.org/a11y/)). I found no public progress since then and no merged protocol; treat it as stalled (unverified).

### 4.2 What this desktop should expose

**One semantic tree per desktop, owned by the compositor.**

1. **Schema: AccessKit.** Roles, names, values, states, bounds and actions (click, focus, set value, scroll into view, expand, select) are already defined, and screen readers get the same data through accesskit_unix. One tree serves people with disabilities and agents. Olo's split, a private agent tree and nothing for screen readers, should not be repeated.
2. **Transport for first-party apps:** a private Wayland protocol extension. Each window pushes full and incremental AccessKit updates to the compositor, as Newton proposed. The compositor holds the latest tree, so reading it costs no round-trips into a possibly busy app. Action requests travel back to the app over the same protocol and act on the widget directly, not through a synthetic mouse click.
3. **Stable identifiers.** Every interactive widget in our kit must carry an author id. AccessKit has the field (`author_id`, [docs.rs](https://docs.rs/accesskit/latest/accesskit/struct.Node.html)). A lint in the kit fails the build when one is missing. Agents address nodes as `app-id / window-role / author-id`, with role-plus-name as a fallback. Ids survive relayout, restyling and translation; names do not.
4. **Actions and commands.** Beyond widget actions, each app declares its commands (menu items and shortcuts with names and arguments) as a list agents can call directly. Olo's `invoke` and Windows' agent connectors both do this. Commands are how agents avoid clicking through menus at all.
5. **Events.** The compositor streams tree diffs, focus changes, window open and close, notifications, and an "idle" signal (no pending frames or work). With these, agents can wait for a condition instead of polling screenshots; Olo's `wait --text` is the model.
6. **Agent API surface.** A CLI (`<name>-screen tree|click|type|key|invoke|wait|look`), and an **MCP server** served per desktop that exposes the same operations as tools. Screenshots, zoomed and cropped to a node, remain available for visual checks.
7. **Input fallback.** Synthetic pointer and keyboard input through one EIS context per agent desktop, implemented with reis, which Smithay already integrates. The compositor knows such input is emulated, and it never reaches the user's seat.
8. **Third-party apps.**

   | App type | How it joins the tree |
   | --- | --- |
   | GTK and Qt | The compositor runs an AT-SPI client that caches each app's tree, converts its positions to screen coordinates (the compositor knows the window's place), and maps roles to AccessKit roles, with a timeout per query as Olo does. Ids come from AT-SPI's `AccessibleId`: Qt fills it from the chain of widget `objectName`s ([Qt MR](https://invent.kde.org/qt/qt/qtbase/-/merge_requests/213)); I found no evidence GTK4 fills it (unverified), so GTK nodes fall back to a path of role and name. |
   | Electron and Chromium | Need `--force-renderer-accessibility` or `app.setAccessibilitySupportEnabled` ([Chromium](https://chromium.googlesource.com/chromium/src/+/HEAD/docs/accessibility/overview.md)) set by the launcher in agent desktops. For the browser itself, a Chrome DevTools Protocol bridge or an extension (Olo's approach) gives DOM-level detail. |
   | Anything else | Screenshot plus coordinates. |

9. **Permissions.** By default an agent sees and drives only its own desktop. Reading or driving the user's desktop, or a window the user hands over, is a grant the user gives. The tree can contain secrets: password fields are marked as protected in AccessKit and their values are never served.

## 5. Virtual invisible desktops for agents

The person's own apps, signed in, on a desktop of the agent's that nobody sees, are decided since 2026-12-27 ([D437](../decisions/D437-an-agent-uses-the-persons-apps-without-disturbing.md)). They are windows of the person's own compositor ([38](38-agents-use-apps.md), part e; T1927). What follows is about the other kind: the screen of an agent's closed environment, with empty copies of apps.

### 5.1 Two designs

| | One compositor, many headless outputs and seats | One compositor process per agent desktop (recommended) |
| --- | --- | --- |
| Isolation | A Wayland client connected to the shared compositor can talk to any global it exposes. Keeping agents apart relies on our policy code. | Separate sockets, processes and cgroups. An agent's apps cannot reach the user's compositor at all. |
| Crash containment | A crash in an agent desktop takes down the user's session | A crash ends one agent desktop |
| Session services | All desktops share one D-Bus session bus. Olo found this sends GTK windows, portal dialogs and notifications to the wrong display. | Each desktop gets its own D-Bus session bus, portal instance and runtime directory (Olo's design) |
| Rendering | Each output needs its own renderer choice. Mixing a GPU renderer for the user with a CPU renderer for agents in one process is possible with Smithay's multi-renderer but untested territory. | Each process picks its renderer: GPU for the user, CPU for agents |
| Resource accounting | Shared, hard to cap | One systemd scope or cgroup per desktop: CPU and memory limits, kill on stop |
| Cost | Lowest: one compositor | Compositor overhead per desktop. Unmeasured for Smithay. Mir quotes about 200 MB for a simple compositor with one app ([Mir docs](https://canonical.com/mir/docs/stable/explanation/performance/)); I expect a lean Smithay instance to be well under that (unverified, measure in the proof). |
| Moving windows between desktops | Possible within one process in principle, though Wayland clients cannot migrate between compositor connections either way | Requires the app to reopen its window on the other side, as Olo does. Only our own apps can do this. |
| Prior art | sway headless outputs with wayvnc ([man page](https://man.archlinux.org/man/wayvnc.1)); niri's open "virtual outputs" PR ([#3800](https://github.com/niri-wm/niri/pull/3800)) | GNOME's headless remote sessions, one headless session per user ([SUSE](https://www.suse.com/c/headless-remote-sessions-in-gnome-part-2)); Olo's Agent Screens; `kwin_wayland --virtual` |

**Recommendation: one compositor process per agent, from the same binary run in a headless mode.**

- **Isolation and crash containment:** these outweigh the memory cost.
- **Packaging and isolation:** the design matches whatever boundary owner question Q7 settles on (same user, separate user, or container), because each desktop is just a process tree we can place anywhere.
- **Code reuse:** the compositor code for the user's desktop and for agent desktops is the same; only the backend differs.

### 5.2 Rendering

- **Agent compositor:** draws with Smithay's pixman renderer, or with its GLES renderer on a software EGL device (llvmpipe) if we want identical shaders, effects included. niri's open software rendering PR ([#3959](https://github.com/niri-wm/niri/pull/3959)) reports all effects, blur included, working on llvmpipe on aarch64, though it is not merged. Start with GLES on llvmpipe so there is one renderer code path; switch to pixman if the proof shows llvmpipe's per-instance memory or thread cost is too high.
- **First-party apps:** draw with vello_cpu into shared-memory buffers (`wl_shm`). No GPU emulation.
- **GTK4 apps:** use GTK's GL renderer on llvmpipe or its Cairo renderer (`GSK_RENDERER=cairo`); measure both.
- **Chromium:** uses its own CPU path (`--disable-gpu`); WebGL falls back to SwiftShader.
- **GPU use (revised after D40).** The original text here said agent desktops never touch the GPU. The owner has since decided that rendering is GPU-first, with CPU rendering as the fallback for cloud agents. Two costs of giving agent desktops the GPU remain and are open as Q64: a GPU shared with agents lets a busy agent stall the user's display (Olo documents a dozen GPU-rendered test desktops freezing the user's session; HACKING.md, `gpu_priority`), and a GPU device inside an agent's container exposes the GPU driver to code the agent runs ([05-agent-runtime.md](05-agent-runtime.md)).

### 5.3 Watching and taking over

- **Viewer:** the agent manager app, a first-party app on the user's desktop, shows each agent desktop live. The agent compositor exports frames through `ext-image-copy-capture-v1` with damage, or through a shared-memory ring for lower latency. A PipeWire stream adds screen-sharing and recording for free. Frames are sent only when something changed, so an idle desktop costs nothing; Olo measured 0.1% of a core.
- **Take-over:** the viewer forwards the user's input into the agent desktop's EIS context and tells the agent compositor to drop agent input until the user hands control back.
- **History:** a JSONL log of every agent action plus damage-based frame recording, as Olo has, so the user can scrub back through what an agent did.

### 5.4 Cost per desktop

Back-of-envelope, to be measured in the proof:
- A 1920×1080 32-bit frame is 8.3 MB; three buffers is about 25 MB.
- Each client window adds its own buffers.
- llvmpipe adds a Mesa context and worker threads per process; pixman does not.
- At rest, a desktop that draws nothing should use no CPU: no timers, frames only on damage.

### 5.5 Isolation

The compositor split gives display isolation. Isolating files and network belongs to the agent runtime decision (Q7, `05-agent-runtime.md`). The vision gives agents full access to the user folder, so an agent desktop is a separate view, not a security boundary.

The desktop can still add useful limits:
- per-desktop cgroup limits;
- no access to the user's clipboard unless granted;
- no portal access to the user's screen;
- secrets typed into an agent desktop without passing through the agent's transcript (Olo's vault feature).

## 6. Third-party app integration

What a theme can achieve in December 2026:

| Target | What we can control | What we cannot |
| --- | --- | --- |
| **GTK3** | Everything: a full CSS theme. Flatpak installs matching `org.gtk.Gtk3theme.*` extensions automatically ([Flatpak docs](https://docs.flatpak.org/en/latest/desktop-integration.html)). | Apps that hard-code their own styling. |
| **GTK4 without libadwaita** | A named theme or `~/.config/gtk-4.0/gtk.css` on the host | **Inside Flatpak, no GTK4 theme mechanism exists** ([request](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/issues/697)) |
| **libadwaita** (most modern GNOME apps) | Dark/light, accent colour from a fixed palette since 1.6 ([post](https://blogs.gnome.org/alicem/2024/09/)), fonts (1.7), high contrast, reduced motion. Unofficially, a user `gtk.css` that redefines libadwaita's CSS variables (`--accent-bg-color` and others) still works on the host ([discussion](https://discourse.gnome.org/t/why-and-how-libadwaita-prevents-theming/17079)). | It ignores GTK themes by design; there is no theming API as of 1.9. Header bars are always drawn by the app, so widget shapes, metrics and corner radii stay Adwaita's. |
| **Qt** | A Qt platform theme plugin of our own (palette, fonts, icons, dialogs) plus a Kvantum theme for widget shapes. Qt honours server-side decorations, so we draw its frames. | adwaita-qt and QGnomePlatform are unmaintained ([repo](https://github.com/FedoraQt/adwaita-qt)) |
| **Electron and Chromium** | Dark mode and accent colour through the portal ([source](https://chromium.googlesource.com/chromium/src.git/+/main/ui/linux/dark_mode_manager_linux.cc)); server-side frames | Everything inside the window |
| **Icons** | A freedesktop icon theme, respected by GTK and Qt | Icons apps bundle themselves, increasingly common in libadwaita apps |
| **Cursors** | Everything, through `wp-cursor-shape-v1`: the compositor draws the cursor ([protocol](https://wayland.app/protocols/cursor-shape-v1)). GTK3, GTK4, Qt, Chromium and Electron all support it, and Smithay implements it. | — |
| **Fonts** | fontconfig defaults, plus the keys below | — |

**The Settings portal must serve more than the standard keys.** Our backend has to serve:

- **`org.freedesktop.appearance`** ([spec](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html)):
  - `color-scheme`
  - `accent-color`
  - `contrast`
  - `reduced-motion` (added in portal 1.21, January 2026)
  - `button-placement`
- **GNOME's `org.gnome.desktop.interface` keys**, because GTK inside Flatpak reads fonts, cursor theme, icon theme and text scaling from them:
  - `font-name`
  - `monospace-font-name`
  - `cursor-theme`
  - `icon-theme`
  - `text-scaling-factor`
  - hinting and antialiasing

  GTK 4.20 stopped falling back to gsettings when the portal lacks them, which broke fonts on KDE ([Arch report](https://gitlab.archlinux.org/archlinux/packaging/packages/gtk4/-/issues/14)). Olo does the same: it publishes its palette through dconf and serves the same keys from its portal.

**How close to "fits in" is realistic.**
- **Consistent everywhere:** colour scheme, accent, fonts, cursors, icons, motion settings and window frames for every app that accepts server-side decorations.
- **Close:** GTK3 apps.
- **Partial:** GTK4, libadwaita and Qt apps.
- **Not themeable:** the interiors of Electron apps.

**Design implication.** libadwaita apps will always look like libadwaita apps in shape and spacing. A design language whose geometry stays near Adwaita's (rounded corners, similar control heights, flat controls) will make GNOME apps look native. A strongly different geometry (BeOS bevels, for instance) will make every GNOME app stand out, whatever the theme does. This is a design decision for the owner.

## 7. Risks of the recommendation and mitigations

| Risk | Mitigation |
| --- | --- |
| Masonry is alpha; breaking changes and gaps (animation, rich text, IME polish). | Pin and vendor. Keep our kit's public API independent of Masonry's so a swap stays possible. Run the proof first. Slint is the prepared fallback. |
| vello_cpu performance at agent-desktop scale on aarch64 is unmeasured by us. | Section 8 measures frame time and CPU at 1080p on both architectures. |
| A self-built compositor takes a year of hardware fixes to become reliable, as cosmic-comp's 2026 history shows. | VM-first (working assumption under Q8). Smithay's DRM code is shared with niri and cosmic-comp, so their fixes flow to us. Narrow the hardware support list early. |
| Smithay lacks HDR, tearing control, session management and Vulkan. | Accept for v1. Track upstream; contribute if needed. |
| GPL code from niri or cosmic-comp is tempting to copy. | The project is MIT (D122): GPL projects are reference only. |
| Agent tree protocol is our own; third-party toolkits will never speak it. | AT-SPI bridge in the compositor; screenshots as fallback. Offer the protocol upstream (the Newton idea) once it works. |
| AT-SPI is slow and fragile. | Cache in the compositor, timeouts per query (Olo's 1.5 s), walk only visible windows. |
| Per-agent compositor memory with llvmpipe. | Measure; switch agent desktops to pixman if needed. |
| Coding agents write most of the code, and the codebase grows faster than anyone reviews it (Olo's situation). | A kit book written for agents, lint rules (ids required, no hard-coded colours), screenshot tests on vello_cpu that are deterministic, and a size budget per component. |
| Bus factor of our dependencies: niri (1), xwayland-satellite (2), Masonry (small team), reis (mostly one person). | Prefer MIT/Apache dependencies we can vendor; keep XWayland out-of-process and optional. |

## 8. Proposed first proof experiment

**Goal:** the smallest thing that shows the stack works end to end, on x86_64 and aarch64, in a VM.

**Pass criteria, checked in order:**

1. **Compositor boots.** A Smithay compositor starts in a VM on a DRM or virtio-gpu output and shows a wallpaper and one layer-shell panel drawn with the kit.

   One question here is practical. OrbStack machines have no display, so the boot test needs a VM with a virtual display (QEMU or UTM with virtio-gpu on the owner's Mac; unverified which works best). Everything from step 3 on runs headless and works in OrbStack.
2. **The look works.** A kit app opens a window with:
   - rounded corners and a large soft shadow drawn by the compositor;
   - an open and close animation;
   - a backdrop blur behind the panel;
   - a text field that shapes Latin, Arabic and CJK text and accepts input from an input method (fcitx5 or IBus through text-input-v3).
3. **Headless agent desktop.** A second, headless compositor instance starts with a CPU renderer, runs the same kit app plus one GTK4 app (GNOME Calculator), and uses its own D-Bus session bus.
4. **The tree.** A CLI reads one merged tree of the agent desktop: the kit app through the AccessKit protocol with author ids, and Calculator through the AT-SPI bridge. An agent (Claude Code) then:
   - computes 12×34 in Calculator by clicking buttons by name;
   - types in the kit app's text field;
   - waits for the result text;

   all without screenshots.
5. **Watch and take over.** The kit app on the user's desktop shows the agent desktop live. Pressing a key takes over input, and agent input is refused while the user holds control.
6. **Numbers recorded:**
   - frame time and CPU of the kit app on vello_cpu at 1080p and 2× scale on both architectures;
   - idle CPU of an agent desktop;
   - memory per agent desktop, with llvmpipe and with pixman;
   - tree read latency for the kit app and for Calculator.
7. **Tells us whether Masonry holds.** Note every Masonry gap hit and the time spent on it. If the text field with IME and the animation layer cannot be made to work in reasonable time, run steps 2 and 4 again with Slint and its Skia CPU renderer before deciding.

## 9. Questions only the owner can answer

1. **Stability or ownership.** Do you accept building on an alpha toolkit (Masonry) and owning the gaps, for a better long-term fit? Or do you prefer a mature toolkit with a stable API and a second language (Slint)?
2. **License (Q12).** Decided 2026-12-11 (D122): MIT for now. Code from GPL projects is reference only; Olo's MIT code stays usable.
3. **X11 apps (Q11).** Decided 2026-12-11 (D118): allowed, through an optional XWayland in a separate process.
4. **Look versus "fits in."** How far from Adwaita's geometry should the design go? The closer it stays, the better GNOME apps will blend in. Olo's square, bevelled BeOS shapes are at the far end.
5. **Agent desktop boundary (Q7).** Do agent desktops run as the user, as a separate user, or in containers? Should apps and windows move between the user's desktop and an agent's, as in Olo?
6. **Software rendering as an absolute.** Do agents ever need GPU-backed apps (WebGL-heavy sites, video), or is "software rendered" absolute for agent desktops?
7. **Screen readers.** (Answered by the owner, 2026-12-29: yes, a reader of the system's own is in the first release, D478.) Is screen-reader accessibility for people a goal for v1? The recommendation gets it nearly free from the agent tree, but testing it is its own work.
8. **Olo.** Do you want to contact Olo's author about collaboration or shared components, given how much the two projects overlap?
9. **HDR and VRR.** Does the first version need HDR? It would push the compositor toward wlroots or toward funding HDR work in Smithay.

## 10. Proof results

Results of the experiments from section 8, added as each one is reviewed. Each spike lives on its own branch and is not product code.

### 10.1 Compositor (branch `spike/compositor`, `desktop/compositor-spike/`)

Reviewed 2026-12-10. The write-up, numbers and evidence are in the spike's README.

**Shown to work**

- One compositor process per agent desktop on upstream Smithay, pinned by git revision. About 2,900 lines of our own Rust; Smithay supplied every protocol needed.
- Isolation: three desktops, each with its own Wayland socket, control socket and D-Bus session bus. A separate session bus per desktop is required: on a shared bus, an app launched in one desktop opened its window in the other.
- An agent control channel: launch apps, list windows, inject keyboard and pointer input, take screenshots, stream frames, and a lock that refuses agent input while a person has taken over.
- Idle cost: zero frames and zero wake-ups, with or without an app open. Repaints are limited to the damaged area.
- The modern look on OpenGL ES: anti-aliased rounded corners, soft shadows, open and close animations.
- Two software rendering paths that produce the same pixels with effects off: OpenGL ES on llvmpipe, and pixman.
- The cloud shape: the same binary in a rootless container with no devices, network or capabilities, driven from outside through its control socket.

**Measured, per desktop at 1920×1080, with no GPU** (taken on a heavily loaded machine, so speed figures are upper bounds)

| | OpenGL ES on llvmpipe | pixman |
| --- | --- | --- |
| Compositor memory | 115–177 MB | 15–17 MB |
| Threads | 20 | 1 |
| Start to first frame, median | 356 ms | 52 ms |
| Scrolling a 1600×900 terminal | 55–150% of a core, 5–18 fps | 5% of a core, 38 fps |
| Rounded corners and shadows | Yes | No; animations only |

The app dominates a desktop's memory: GNOME Calculator alone is 200–280 MB.

**Not shown**

- Real-hardware GPU performance. The GPU path itself now runs; see the follow-up below.
- Pixman cannot draw rounded corners or shadows without a small change to Smithay's pixman renderer.

**Consequences for the design**

- Section 5's design (one headless compositor process per agent, each with its own session bus) is confirmed as workable.
- Each agent desktop needs a unique socket name and its own runtime directory.
- Which software renderer agent desktops use without a GPU, and whether they need the modern look, are open (Q61, Q62).

**Follow-up on a GPU and on screen (branch `spike/compositor-gpu`, reviewed 2026-12-10)**

Run in the GPU-accelerated VM of section 10.2, which was otherwise idle. These numbers replace the earlier ones taken under load.

- The GPU path works: OpenGL ES on the VM's virtual GPU, with the same output as the software paths.
- GPU buffer sharing (dmabuf) works once the compositor tells clients which device it uses (linux-dmabuf version 4 with feedback). Without that, GTK 4 apps drew windows with no text. Offering dmabuf on the software paths crashed Mesa, so those offer shared memory only.
- A first real-display backend (DRM/KMS with libseat and libinput, about 350 lines) puts the compositor on the VM's screen, with rounded corners and shadows, keyboard and pointer input, and frames driven by page flips.
- Shell panels (a layer-shell bar), popup menus and clipboard between apps all work. Popups needed popup grabs, which the first version lacked.
- Both known bugs are fixed: single-app mode now fills the output, and shadows are correct at scale 1.5.

| Per desktop at 1920×1080 | GPU (virtual, through the VM) | OpenGL ES on llvmpipe | pixman |
| --- | --- | --- | --- |
| Idle CPU and wake-ups | 0 | 0 | 0 |
| Threads | 2 | 14 | 1 |
| Compositor memory (RSS) | 62 MB | 151 MB | 17.5 MB |
| GNOME Calculator memory | 123 MB | 234 MB | 234 MB |
| Scrolling a large terminal, compositor CPU | 6–15% | 265% | 6% |
| Start to first frame, median | 88–188 ms | 116 ms | 9 ms |

The GPU column measures the VM's virtual GPU, where every buffer upload crosses to the host; it is not a measure of real hardware. Still not shown: real-hardware GPU performance, frame pacing at the display's refresh rate, cursor themes, keyboard repeat, hot-plug and multiple outputs.

### 10.2 GPU-accelerated development VM (`desktop/dev/gpu-vm/`)

Reviewed 2026-12-10. An aarch64 Fedora guest in UTM on the owner's Apple Silicon Mac, created and driven entirely from scripts. Details, numbers and limits are in that folder's README. All VM files live under the gitignored `build/vm/`.

**Shown to work**

- OpenGL ES 3.0 through virgl, accelerated by the Mac's GPU. Existing compositors (sway, labwc, weston) render with it and show in the VM's window.
- Vulkan 1.4 through Venus for simple programs.
- Heavy scenes run 10 to 50 times faster than software rendering. Light scenes gain nothing, because each frame costs 1 to 3 ms of round trip to the host.
- Start, stop, run a command, copy a checkout, and take a screenshot from the host, all without prompts.

**Does not work**

- wgpu programs draw simple scenes correctly but abort on exit, and most of wgpu's own GPU tests fail. Vello does not run: most of its compute shaders fail to compile in the host's Vulkan-to-Metal layer.
- Compositors that render with Vulkan show a black screen or crash.
- The VM stalls while the Mac's display is asleep; the scripts wake the display briefly to work around it.
- The shared folder is about 100 times slower than the guest's disk for creating files, so builds run on a copy inside the guest.

**Consequences**

- The compositor's GPU path (OpenGL ES) can be tested here (Q63).
- The GPU paths of the UI framework candidates cannot: all of them draw through wgpu or Vello on the GPU. Measuring those needs a Linux machine with a native GPU driver (Q66).
- This VM is still the way to see and use the desktop on screen during development.

### 10.3 UI framework: GPUI (branch `spike/kit-gpui`, `desktop/kit-spike-gpui/`)

Reviewed 2026-12-10. GPUI 0.3.0, the first release from its own repository. Full write-up in the spike's README. Numbers were taken on software rendering on a heavily loaded machine, so they are upper bounds; real-GPU performance was not measured.

| Requirement | Result |
| --- | --- |
| React-like, UI in code (D41) | Meets. Render functions, entities as state, hook-like keyed state. |
| SQLite drives the UI (D41, spec 10) | Meets. About 500 lines of our own data layer; a one-row change at 10,000 rows propagates in 11 ms; writes from another process show up. |
| Text and internationalisation (D42) | Partly. Shaping, fallback, CJK, Indic scripts and input methods work. Caret and selection are wrong in right-to-left text, there is no Thai word breaking, and the common colour-emoji font format renders blank. |
| Accessibility (D42) | Partly. Roles, names, states and stable ids work over AT-SPI. Screen readers cannot read text-field contents or static text on Linux. |
| GPU-first with a software fallback (D40) | Meets functionally, including in a rootless container. Idle costs nothing. |
| Modern look | Partly. Rounded corners, soft shadows and gradients work; no backdrop blur and no way to add one. |
| Layer-shell panel | Works. |
| Hot reload (D45) | Not close to React. Render and handler edits in the binary crate patch in 7 to 20 s and keep state; edits in library crates do not take effect; a change to a component's fields crashes the app. |

**Other findings**

- GPUI has no widgets. The main community component library is built on an incompatible fork.
- Every drawn frame repaints the whole window: 20 to 25 fps for an animation at 1080p in software. This is the cost Olo measured before it dropped GPUI on 2026-11-10 and kept only its lower half.
- Most fixes belong upstream, where a contributor agreement is required and contributions from autonomous agents are refused. In practice we would maintain a fork.
- As a host for React in a Node process: possible, but GPUI has no retained tree to mutate, so we would build one beside it.
- Memory 300 to 390 MB per app; the demo binary is 28 MB stripped; a clean release build took 57 minutes on the loaded machine.

### 10.4 UI framework: Xilem on Masonry (branch `spike/kit-xilem`, `desktop/kit-spike/`)

Reviewed 2026-12-10. Xilem and Masonry 0.5 on our own Wayland client code (smithay-client-toolkit, no winit), with Vello on the GPU and vello_cpu as the fallback. Full write-up in the spike's README. Speed numbers were taken on a heavily loaded machine; real-GPU performance was not measured.

| Requirement | Result |
| --- | --- |
| React-like, UI in code (D41) | Partly. Views are functions of state and the framework diffs them, but this is the Elm architecture: no component-local state, no keyed lists, heavy type annotations and long compiler errors. |
| SQLite drives the UI (D41, spec 10) | Meets, except keyed lists. About 450 lines of our own data layer; each write rebuilds only the affected row; writes from another process show up. Deleting a row rebuilds the rows after it. |
| Text and internationalisation (D42) | Mostly. Latin, Arabic, CJK, Devanagari, Thai and colour emoji are correct, the caret moves correctly through mixed-direction text, and input methods work. Korean syllables without a final consonant render as separate letters, a bug probably in Parley. |
| Accessibility (D42) | Mostly. Over AT-SPI: roles, names, text contents, focus, stable ids and actions. Setting a text field's value over AT-SPI is ignored. Speech was not tested. |
| GPU-first with a software fallback (D40) | Meets. The same code renders on either path with matching output. The CPU path is fast: 55 fps at 1080p on one core, 43 MB. Software Vulkan is far slower, so a machine with no GPU should use the CPU path. |
| Modern look | Meets with a caveat. Rounded corners, soft shadows, blur and a spring animation work on both paths. Backdrop blur works only when a widget knows what is behind it. |
| Layer-shell panel | Works. |
| Hot reload (D45) | Does not work. Patches build and report as applied but never change the running app, and a change to the state struct crashes it. Rebuild and restart took 26.5 s on the loaded machine; state kept in SQLite survives. |

**Other findings**

- Our own host code is about 1,850 lines. It still owes clipboard, cursor shapes, popups, drag and drop, window decorations and partial damage.
- About a dozen gaps in Masonry, Xilem, vello_cpu and Parley, some needing upstream changes: vello_cpu's multi-threaded mode panics on blur, there is no animation framework, and virtual lists rebuild every visible row on each scroll step.
- As a host for React in a Node process: a good fit. Masonry is a retained widget tree with create, update, insert, remove and swap operations; it runs on its own thread, and scrolling, text editing and animation stay on the Rust side. It lacks a CSS-style flexbox layout, which Taffy could supply.
- Idle costs no CPU. The demo binary is 20 MB stripped.

### 10.5 React in TypeScript on a native UI (branch `spike/react`, `desktop/react-spike/`)

Reviewed 2026-12-10. Real React, written in TypeScript, drives a native window with no webview and no browser engine. The renderer is about 425 lines of TypeScript and 600 lines of Rust on top of Blitz, the element tree that Dioxus Native also uses (CSS through Stylo, layout through Taffy, text through Parley, drawing through Vello). It loads into Node, Bun and Deno as one native module, and a second host embeds the QuickJS-ng engine directly.

**Shown working**

- A counter, a text field with a filtered scrolling list, and a task list driven by SQLite on the pattern of [10-reactive-data.md](10-reactive-data.md), where only the changed row re-renders.
- Hot reload on Node: a median of 153 ms from saving a file to the change on screen, over nine edits (84 to 831 ms). Component state survived a style edit and a handler edit. Adding a hook reset that one component, which is React's own rule; state held in SQLite survived everything.
- The accessibility tree as JSON with stable ids, and agent actions by id in 21 to 64 ms.

**Measured** (CPU rendering, a 460×620 window, a shared machine; memory is stable to about 1 MB, start-up times are indicative only)

| Runtime | Demo app memory | Each further app | First frame | Runtime on disk |
| --- | --- | --- | --- | --- |
| Node | 105 MB | about 45 MB | 85 ms | 146 MiB |
| Bun | 80 MB | 18 to 32 MB | 114 ms | 102 MiB |
| Deno | 101 MB | 52 MB | 190 to 370 ms | 84 MiB |
| QuickJS-ng, embedded | 46 MB | 22 to 24 MB | 43 ms | 24.5 MiB in all |

- The JavaScript runtime is the main cost: 55 to 59 MB for Node and Deno, 27 MB for Bun, 6 to 8 MB for QuickJS. React adds 3 to 7 MB. An empty Blitz window adds 31 to 42 MB.
- A 1,000-row list took 462 ms to appear on Node and 993 ms on QuickJS, and a one-row change took 89 ms and 184 ms. The spike has no list virtualisation and repaints the whole window.
- Hot reload, the debugger and the agent socket exist only on Node. The QuickJS host has no Node API and cannot load npm packages with native code; every system API would be ours to write.

**Caveats**

- The spike compares its 46 MB to the 43 MB of the Xilem proof, but that figure was for a 1920×1080 window and this one is for 460×620. The gap to a Rust app is probably wider. Q67 measures both at the same size.
- Blitz is a beta. Found in this spike: clicks reach list rows scrolled out of view, scrolling back up barely moves, placeholder text is not drawn, and its accessibility tree has no bounds, ids or actions (the spike adds them).
- Not verified: the GPU path, input methods, and screen-reader access.
- Estimated, not measured: hosting React on Masonry instead of Blitz would save little memory (0 to 10 MB), take 3 to 6 weeks, and give React Native-style components with no CSS.

**Building the runtime from source (D18).** QuickJS-ng is an ordinary offline Rust build. Node is routine but heavy. Deno needs a Chromium-style V8 build. Bun is the hardest: its own WebKit fork with pinned Zig and LLVM.

**The spike's recommendation,** for the owner to weigh: keep the shell and always-running apps in Rust, and offer TypeScript in two tiers, an embedded engine for light apps and Node where an app needs npm and accepts the cost.

### 10.6 UI framework: Dioxus Native (branch `spike/kit-dioxus`, `desktop/kit-spike-dioxus/`)

Reviewed 2026-12-10. Dioxus is a React-like Rust framework: components, hooks, keyed lists and signals, with the UI written in a Rust macro. Its native renderer, Blitz, is an HTML-style element tree styled with real CSS, using Firefox's CSS engine (Stylo), Taffy for layout, Parley for text and Vello for drawing. Pinned to Dioxus 0.8 alpha and Blitz 0.3 beta.

**Is it a web renderer?** No JavaScript engine, no webview and no network stack are in the built app. The web-derived parts are Stylo and an HTML parser.

**Shown working**

- All ten proof steps, including the SQLite-driven task list with row-level re-rendering, a 10,000-row list, a layer-shell panel, an agent socket, and the CPU renderer in a container with no devices.
- Rounded corners, soft shadows and 60 fps animation. Blur behind a panel (`backdrop-filter`) does not render at all.
- Eight problems in Blitz had to be fixed or worked around, in about 600 lines of vendored changes: a crash when a screen reader reads text, input-method positioning, missing accessibility actions, no frame pacing on the CPU path, and others.

**Hot reload** (the best of the three Rust candidates)

| Edit | Save to screen | Component state |
| --- | --- | --- |
| Markup or inline style | 0.05 to 0.11 s | Kept for the edited component; child components reset |
| Logic in an event handler | 1.5 to 3.1 s | Reset |
| New state in a component | 2.0 to 4.8 s, no crash | Reset |
| Edit in a library crate | 0.9 to 2.0 s | Reset |
| Rule in the stylesheet file | Never appeared | – |

- 35 hot-patches and 29 template reloads in one session, with no crash or restart. A broken edit showed the compiler error and kept the app running.
- State held in SQLite survived every reload, so with the pattern of [10-reactive-data.md](10-reactive-data.md) a reload loses only text being typed.
- The tool's first build took about 50 minutes, once per checkout.

**Cost** (CPU renderer, 1920×1080 window; timings taken under heavy load are indicative only)

| | Dioxus Native | Xilem on Masonry (10.4) |
| --- | --- | --- |
| Memory, minimal app | 83 to 86 MB; 53 to 56 MB with malloc arenas capped | 43 MB peak for its demo |
| Memory, demo app | 96 to 98 MB; 64 to 67 MB with arenas capped | 43 MB |
| Each further app | 41 to 53 MB | not measured |
| Binary, stripped | 32 to 35 MB | 20 MB |
| Style and layout per animated frame | 1.0 ms | – |
| Start to first frame, warm | 136 to 253 ms under load | not measured |
| Idle CPU | 0 | 0 |

- About 30 MB of the default memory is allocator overhead from the renderer's 17 threads, removable by configuration. The Xilem figure used a single-threaded renderer, so the two are not yet like for like (Q67).
- The spike estimates the HTML and CSS model itself at 10 to 15 MB of memory per process and 4 to 6 MB of binary.
- Every frame repaints the whole window; there is no damage tracking. A one-row change in the long list took 14 ms, of which 13 ms was painting.

**Gaps and risks**

- Text: Korean renders as separate letters (the same bug as in 10.4, probably in Parley), right-to-left input fields align left, the input-method candidate window is misplaced, and screen readers cannot read text-field contents.
- At 1.5× scale, right and bottom border edges are dropped.
- No layer-shell support in the windowing library; the spike's panel uses its own host without keyboard, input methods or accessibility.
- Blitz is developed almost entirely by one person, its APIs are not stable, and we would carry patches until they are accepted upstream.
- Stylo is licensed MPL-2.0, which is file-level copyleft (Q71).
- Not verified: real-GPU performance, a screen reader speaking, IBus.

### 10.7 Same-method benchmark of the candidates (`desktop/bench/`)

Run 2026-12-10. The proofs above measured different things at different window sizes and settings, so every candidate was measured again the same way: the same headless compositor, CPU rendering, windows fixed at 800×600 and at 1920×1080, and a GTK 4 app as a reference. The method, every table and the raw data are in [`desktop/bench/README.md`](../desktop/bench/README.md).

Two configurations were measured. **Tuned** pins the app to one CPU with a single allocator arena, which removes the effect of renderer thread pools and repeats to within about 2 MB. **As built** is each app's default; its memory depends on how many renderer threads have run, so it is a range, and the quiet-machine end is the realistic one.

Task-list app, memory as PSS:

| | Xilem | Dioxus Native | React, QuickJS-ng | React, Bun | React, Node | GTK 4 minimal | GNOME Calculator |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Memory, 800×600, tuned | 16 MB | 40 MB | 28 MB | 64 MB | 79 MB | 29 MB | 47 MB |
| Memory, 1920×1080, tuned | 24 MB | 56 MB | 52 MB | 87 MB | 101 MB | 35 MB | 54 MB |
| Memory, 800×600, as built on a quiet machine | 30 MB | 75 MB | – | 84 MB | 105 MB | 39 MB | 60 MB |
| Each further app, 1920×1080, tuned | 14 MB | 27 to 31 MB | 26 to 27 MB | 34 to 36 MB | 38 to 43 MB | 22 to 25 MB | 25 MB |
| CPU time to first frame | 58 ms | 36 ms | 40 ms | 76 ms | 85 ms | 182 ms | 389 ms |
| CPU time for a one-row change in 1,000 rows | 99 to 102 ms | 13 to 24 ms | 34 to 43 ms | 22 to 30 ms | 19 to 27 ms | – | – |
| Shipped size, stripped | 20 MB | 35 MB | 26 MB | 129 MB | 175 MB | – | – |

What it shows:

- Xilem on Masonry uses about half the memory of a GTK 4 app. Blitz, under both Dioxus Native and React, is in the same range as GTK 4 apps and about twice Xilem.
- Every Rust candidate, and React on the embedded engine, reaches its first frame on less CPU time than a minimal GTK 4 window.
- For React, the cost is the JavaScript runtime. On the embedded engine it is no heavier than Dioxus Native; Node adds about 45 to 50 MB per app.
- Xilem's one-row change is four to eight times more expensive than the others. The cause was not investigated; the Xilem proof had already found that it has no keyed lists.
- All candidates use no CPU when idle.

What it does not show:

- GPUI. It has no CPU renderer, so it ran on software Vulkan (185 to 355 MB per app). That measures the software GPU, not GPUI.
- Anything on a real GPU, a cold start, or memory after long use.
- A like-for-like task list: the four are different apps. The minimal apps are closer, and show the same ordering.
- Animation: each proof animates a different scene.

### 10.8 First hardware (D117) and what it means for the desktop

The first real machines are a MacBook Air M5 and a Mac mini M6 on aarch64, and a Framework 13 and probably an Alienware desktop on x86_64.

- A high-density laptop panel is an early target, so fractional scaling must be right from the start. The compositor proof handles 1.5×; Blitz drops border edges at that scale (10.6).
- Nvidia on a desktop is an early target. The compositor's GPU path has only run on a virtual GPU so far.
- The two x86_64 machines have native GPU drivers on Linux, so they are where the frameworks' GPU rendering can first be measured (Q66).
- Touchpad quality is a planned workstream (Q111) that belongs with the compositor's input handling. It has not started.
- **Decided, D200 (owner, 2026-12-21):** trackpad feel and scrolling are the compositor's, the same for every app: pointer acceleration, scroll distance, the glide after the fingers lift, gestures and palm rejection are decided there and by no app or toolkit, aiming at the feel of macOS or better. It starts after window frames and the desktop's first pieces are on the image. Open: how it is built (the owner leans to a library of our own from the trackpad's raw contacts, inspired clean-room by others), how other toolkits are kept from adding their own glide, and how parity is measured.
- **Decided, D487 (owner, 2026-12-30):** every app may hold the mouse pointer and read the mouse's own movement, as 3D games and drawing programs need: only the window in front, and only after a click in it. Every key that leads out of an app still works and gives the pointer back, as does another window coming to the front. The first time an app does it, a short line says how to get the pointer back; no question is asked. To be built (T1672). Record: [D487](../decisions/D487-an-app-may-hold-the-pointer.md).
- **Decided, D202 (owner, 2026-12-21):** stuck windows, minimize and not answering. No key chord moves any window. A window whose app has stopped answering (3 seconds without an answer) is darkened and shows a spinner, and can be dragged from anywhere in it unless it is fullscreen; our own apps' declared drag region is handled by the compositor and works when the app has hung; the dock and the window overview will be able to move any window. Minimize waits for the dock.
- **Decided, D205 (owner, 2026-12-21, as trials):** display scale between 1x and 2x. An app that can draw at any scale, ours among them, draws at the exact scale and the compositor shows its pixels one for one ("Let's go with a for now. We'll see how it feels."); a 1 pt line is the nearest whole number of device pixels, a half rounded down: one at 1.25 and 1.5, two at 1.75 ("Let's try b."). Open: which scales are offered and how the default is picked, X11 apps, and whether both hold once felt. The analysis is `desktop/compositor/docs/proposals/display-scale.md` (T268); examples in the canvas, T289.
- **Decided, D208 (owner, 2026-12-21):** the display scales offered are steps of 25 percent, each nudged so the screen divides into whole points, shown as the size each looks like; the default is picked from the screen's density (about 125 points per inch on a laptop's panel, 110 on a desktop screen); X11 apps scale themselves from the hints the desktop sets, and a switch per app in the system's menu (X11 apps only) has the compositor scale it by 2 instead. Not decided: D205's exact drawing against everything drawn at 2 and shrunk ("I haven't fully decided"); the compositor offers both with a switch to compare on a real screen (T292). Refines D205.
- **Refined, D285 (owner, 2027-01-01), for now:** the sizes offered are resolutions that real screens have, drawn at the next whole scale and shrunk once to the screen's pixels; 1440x900 is the default on the M1 Air, for every account. Other screens keep their default. Exact drawing stays beside it, and the choice between the two ways is open. Not built yet (T3204).
- Owner's requirements for it, 2026-12-15: natural scrolling ("I'm going to need the OS to support natural scrolling so that my trackpad feels natural to use") and pinch to zoom on the touchpad. Natural scrolling is to be on by default for touchpads and a setting; pinch reaches apps as a gesture event of the framework (spec 13).
- Scrolling feel, owner, 2026-12-15: the edge resistance, the bounce and the momentum of our own scrolling match macOS "as much as possible". The physics are the framework's (identical on every platform it runs on) and are fitted against recorded traces of an AppKit scroll view; the fit and its residuals are recorded in spec 13 when done.

### 10.9 Power (D119), systemd (D123) and Flathub (D124)

**Power.** Sleep and power management on laptops is the one thing the owner will not compromise on (D119). For the compositor and shell, these are hard requirements: no work when nothing changes, correct idle and lid handling, and reliable wake. A choice that costs battery must be flagged. The workstream is Q115 and has not started. What the proofs already show:

- Good: the compositor and every framework candidate use no CPU when idle. The compositor makes no wake-ups at all when idle; the Rust apps make about two a second.
- To flag: Blitz repaints the whole window for any change (10.6), so a blinking caret or a clock tick redraws everything. Partial repaint is needed before it ships on a laptop.
- To flag: GPUI also redraws the whole window (10.3).
- To flag: Bun wakes 100 to 150 times a second when idle (10.7). Node and the embedded engine do not.
- Not yet measured: power on real hardware, GPU power states, frame pacing on a real display, and the two idle wake-ups a second in the Rust apps.
- A rule for our own code: draw only on damage, drive animation from the display's frame callbacks, and stop all timers when a window is hidden or the screen is off.

The sleep and power plan is [22-sleep-and-power.md](22-sleep-and-power.md); its section 5.5 lists what it asks of the compositor and shell, and nothing there conflicts with the proofs. What the compositor proof does not do yet, against that list:

- It does not listen for logind's "preparing for sleep" signal, so it cannot yet draw and present the lock screen before the machine sleeps. The lock frame must be on screen before the compositor lets sleep proceed, because systemd may freeze the user's session straight after.
- It draws the pointer as part of the scene, not on a hardware cursor plane, so moving the pointer redraws the screen and would defeat panel self-refresh.
- It never turns the display off.
- It drives one GPU. Rendering on the integrated GPU while leaving a discrete one asleep is untested.
- On battery, an agent desktop rendered in software should use the plain CPU renderer: scrolling a terminal cost 6% of a core with pixman and 265% with llvmpipe (10.1). This bears on Q61 and Q64.

**systemd.** systemd stays as init and service manager behind our own interfaces (D123). Seat and session handling through logind, which the compositor proof already uses by way of libseat, is a safe assumption.

**Flathub.** The catalog includes all of Flathub (D124). Most of those apps are GTK or Qt, so a matching theme for them, client-side decoration handling and the portals they expect are requirements, not extras.

### 10.10 Utility-class styling on Blitz (branch `spike/style`, `desktop/style-spike/`)

Reviewed 2026-12-11. The owner asked whether Dioxus Native can give a React and Tailwind-like experience with no CSS files to manage, and whether TypeScript can share it. One screen was written only with Tailwind v4 class names, in Dioxus and in React, and compared against a browser.

**What works**

- With the stylesheet from the official Tailwind tool, the screen renders on Blitz as it does in Chromium, in both Dioxus and React: layout, spacing, type, colours through variables, a dark theme, borders, shadows, gradients, hover and active states, and a transition. Stylo accepts everything Tailwind v4 emits.
- Four things do not render on Blitz whatever made the stylesheet: `focus-visible:`, the ellipsis of `truncate`, `line-clamp-*`, and container queries. Input placeholders are not drawn. Transforms whose arguments are variables are ignored.
- The same class strings work from TSX (`className`) with the same stylesheet.

**Generating the stylesheet without Node**

- A Rust crate, encre-css (MIT, Tailwind v4 names), generates it from a build script, so the app developer writes no CSS and runs no tool. It is not yet good enough as it stands: `size-*` is missing, breakpoints come out in the wrong order, `divide-y` is misplaced, and its transforms hit the Blitz bug above. On the test screen this visibly breaks two of nine cards. It produced 10,484 of 11,024 class names against 10,994 for the official tool. We would carry fixes or contribute them.
- The official Tailwind tool is a 106 MB binary with a JavaScript runtime inside.

**Hot reload of classes** (under `dx serve`)

| Edit | Save to screen |
| --- | --- |
| A class already in the stylesheet | 0.04 to 0.27 s |
| A class not yet in the stylesheet | 0.05 to 0.65 s, typically under 0.1 s |
| A class inside a compile-time-checked `tw!("…")` | 0.33 to 0.50 s |

New classes reload through a small watcher of our own that regenerates the stylesheet in the app (1 to 2 ms) and replaces the text of a plain `style` element. This also explains the result in 10.6 where stylesheet edits never appeared: Dioxus's own stylesheet element is inserted once and ignores later changes.

**Cost**, minimal app at 800×600: an on-demand stylesheet (only the classes used) costs nothing measurable. A complete fixed set (8,900 classes, 694 KB) costs about 10 MB and 17 ms of CPU per app, and the memory is not shared between apps. On demand is therefore the default to prefer.

**Checking.** A 40-line macro makes an unknown class a compile error.

**Missing next to React and Tailwind:** editor completion of class names inside `rsx!`, a class-merging helper, and a component library. Not tested: arbitrary values, `group-*` and `peer-*`, animations, and the cost at 1920×1080.

### 10.11 Later decisions that touch the desktop (D129 to D132, 2026-12-12)

- **Reference machine for sleep (D130).** The Framework 13 with Intel integrated graphics is the first real GPU and display for the compositor's sleep work: lock before sleep and powering the panel off.
- **Account wiping (D131).** The last administrator cannot wipe their own account until another account is an administrator, and wiping leaves backups alone. Settings and the sign-in screen must follow this.
- **Performance tuning (D132).** Build flags and scheduler tuning in the manner of CachyOS are a direction, not yet a design (Q119). Sleep and power (D119) win any conflict. What the desktop work can say so far:
  - Every measurement in section 10 was taken on aarch64. Nothing has been measured on x86_64, so there is no evidence yet for or against a higher minimum processor level.
  - The parts most sensitive to processor features are the CPU renderers: pixman in the compositor, vello_cpu in the apps, and llvmpipe. They are also what agent desktops use on cloud machines without a GPU (D40), so a minimum processor level on x86_64 has to hold for those machines too, not only for the owner's hardware.
  - Apps from Flathub are built elsewhere and gain nothing from our build flags.
  - No scheduler has been compared. The compositor's frame pacing has only run in a virtual machine.

The performance study, [24-performance.md](24-performance.md) section 4, then found by desk research that the CPU renderers choose their fast paths when they run, not when they are built: pixman, llvmpipe and vello_cpu all detect the processor at run time. A higher build baseline therefore does little for software-rendered desktops. Two build rules follow for the desktop's own code, adopted here:

- Keep vello_cpu's default `std` feature on, because its run-time detection depends on it. None of the proofs turns it off directly; what their dependencies do was not checked.
- Prefer run-time selection of fast paths to a raised minimum processor level.

The minimum processor level itself is the owner's choice (O1 in that spec).

### 10.12 Widened goals (D49 to D51, 2026-12-14) and what they change

The owner widened the goal while the framework was being chosen:

- **We are the vendor (D49).** The platform has its own UI style, for the desktop and every app we ship. "Native" on this platform means our style.
- **The framework is a product (D50).** We ship it for others to build apps with, ideally from one codebase that also targets macOS and Windows.
- **State of the art (D51).** Agent control through easy visibility into apps, accessibility, and rich animations and transitions. Building here should not feel like a downgrade from macOS.

Criteria this adds to the comparison in Q4:

| Criterion | What is asked of a candidate |
| --- | --- |
| Our style at platform level | We can define the look once and every app follows, without per-app work |
| Reach | The same app code runs on macOS and Windows; how finished those targets are. The web is not required, so a candidate gains nothing for having a web target and loses nothing for lacking one |
| Look on other platforms | Ours everywhere, or each platform's own (Q72) |
| Fit for outside developers | A familiar model, documentation, stable APIs, tooling |
| Animation | A real animation and transition system, with layers and blur |
| Agent access by default | Every app exposes a readable, drivable structure with no work by its developer |
| Accessibility by default | Complete, including text fields |
| UI language (D52) | TSX, or Rust. A Rust UI macro counts only if autocomplete and type checking work inside it. A separate UI language counts against a candidate |
| Text on macOS (D53) | Text fields use the platform's own text controls, so dictation, Siri and similar system features find them |
| No GTK (D54) | The framework does not depend on GTK; rendering on our platform is chosen for speed |
| Our platform's own pieces (D55) | On our OS a candidate is not credited for inheriting GTK's controls or accessibility, nor marked down for lacking them, if it lets us build them |
| Accessibility on macOS (D56) | Assistive technologies on macOS can find and operate the app's interface to some degree; a candidate that leaves macOS apps invisible to them is out |
| Styling (D57) | Styled components declared once with Tailwind classes and typed variants, in the manner of Tiwi, in TypeScript and in Rust; autocomplete and checking work inside the class strings |

The proofs in 10.3 to 10.7 were judged without these criteria and need re-reading against them. The proofs started on 2026-12-14 (GTK 4 from Rust, React on GTK 4, Native Shell, Day) were told of them while running.

### 10.13 React in TypeScript on GTK 4 (2026-12-14)

A proof on branch `spike/react-gtk`, in `desktop/react-gtk-spike/`. It uses GTKX, the only live React renderer for GTK 4 on Node: a React reconciler over TypeScript bindings generated from GTK's interface files, with a Rust addon that calls GTK one function at a time. GTKX is MPL-2.0, has one author, and made twelve releases in five weeks.

**What worked,** with real pointer and keyboard input:

- a counter, a filtered list, the SQLite task list (only the touched row re-renders) and a 1,000-row list on GTK's virtualised list;
- our own look from a clean slate: rounded corners, layered soft shadows, gradients, transitions and keyframes, with no Adwaita styling;
- hot reload with state kept: median 100 ms for a style or handler edit, 104 ms for a new hook (that component remounts, as React's rule says);
- right-to-left editing and a Pinyin input method;
- the accessibility tree with no work by the developer. Stable ids needed a ten-line helper of ours;
- a layer-shell panel, with a preloaded library and a thirty-line helper;
- the same bundle on Bun.

**Measured** with the `desktop/bench` method, single-CPU configuration:

| | GTKX on Node | GTKX on Bun | React on Blitz, Node | GTK 4 in C |
| --- | --- | --- | --- | --- |
| Memory, task list, 800x600 | 130 MB | 129 MB | 79 MB | 29 MB |
| Memory, task list, 1920x1080 | 139 MB | 134 MB | 101 MB | 35 MB |
| Each further app, 1920x1080 | 74 to 76 MB | 69 MB | 38 to 43 MB | 24 MB |
| CPU to first frame, task list | 248 ms | not measured | 85 ms | |
| One-row change in 1,000 rows | 6 to 18 ms | | 19 to 27 ms | |

Most of the memory is the JavaScript engine plus the generated bindings for all of GTK, which are private to each process. A lighter engine cannot host GTKX without porting its native layer.

**The main weakness: one thread.** GTK runs on the JavaScript thread. During a two-second busy loop in JavaScript, a running CSS animation drew no frames, typing and scrolling froze on screen, and an accessibility query from another process waited 1.8 seconds. In the Blitz design, with the UI on its own thread, only React updates were delayed.

**Styling.** Layout is widget properties, not CSS: GTK's CSS has no flexbox, grid, gap or width. Paint is good: custom properties, `calc()`, modern colour functions, shadows, transforms, transitions and keyframes. Tailwind's output does not load. A generator for paint-only utility classes is feasible and would be ours to write.

**Against the widened goals (10.12):**

- **Our style at platform level (tested):** a stylesheet installed as the GTK theme restyled an app that has no CSS of its own. It also restyles plain GTK apps, but not apps built on libadwaita.
- **Reach (desk check):** GTKX is Linux only, with no stated plan for macOS or Windows.
- **Animation:** CSS transitions and keyframes, revealers, stack transitions and libadwaita's springs are reachable. All stop while JavaScript is busy. There is no layer tree, backdrop blur or matched-geometry transition.
- **Agents and accessibility:** GTK's tree, the most complete on Linux, with no developer work. A virtualised list exposes only the rows that exist as widgets.

**Not tested:** the GPU renderer (everything ran on GTK's CPU renderer), a screen reader speaking, libadwaita's animations, and GTK on macOS or Windows.

**Reading:** a complete and pleasant React stack for apps on our OS only, at about 1.6 times the memory of React on Blitz. The shared thread and the Linux-only reach count against it under D50 and D51.

### 10.14 Day (2026-12-14)

A proof on branch `spike/kit-day`, in `desktop/kit-spike-day/`. Day (github.com/daybrite/day, MPL-2.0, version 0.8) is a Rust framework with a SwiftUI-like reactive API that renders with each platform's own toolkit; on Linux, GTK 4 with libadwaita.

**What worked** on GTK 4: every step except two. The window at scale 1 and 1.5 on both GTK renderers, the basics, the SQLite task list (a write from another process shows in 63 to 115 ms), a virtualised 10,000-row list, text in every script tested, a layer-shell panel through an escape hatch, the CPU renderer in a rootless container, and rounded corners, soft shadows, gradients, springs and layout animation through Day's own API. The input method was not tested.

**What did not:**

- **No hot reload, by design.** Rebuild and restart took 3.1 to 3.3 s from save to a new window, and the app's state is lost. There is no TypeScript path in the framework itself.
- **libadwaita is required** and cannot be removed; the GTK backend uses it throughout.
- **Stable ids do not reach the accessibility tree on GTK.** Day's own automation channel has stable ids and is fast (1 to 8 ms a step), but it is off unless the app is started for it, and it covers only controls the developer gave an id.

**Our own look, as platform vendor (D49):** one GTK stylesheet restyled every Day screen with no app change. The hazard showed too: the theme outranked an app's own styles and made text on a white card unreadable. Day neither models nor tests styling from underneath. A backend of our own in place of a theme would be 10,000 to 30,000 lines, judging by the existing ones, against an interface that is unstable and unpublished.

**Measured** with the `desktop/bench` method, GTK's CPU renderer:

| | GTK 4 in C, minimal | Day, minimal | Day, task list |
| --- | --- | --- | --- |
| Memory, 800x600, single CPU | 28 MB | 39 MB | 43 MB |
| Memory, 1920x1080, single CPU | 35 MB | 41 MB | 43 MB |
| Each further app, 800x600, single CPU | 11 MB | 15 MB | 14 to 16 MB |
| CPU to first frame, minimum | 36 ms | 72 ms | 56 ms |
| Stripped binary | 68 KB | 5.3 MB | 5.9 MB |

Idle is 0% CPU with no wake-ups. A continuous animation took 64% of a core on GTK's CPU renderer. A change in the task list re-runs every visible row's bindings: 4 ms at 800x600, 16 ms at 1920x1080.

**Ownership:** five months old; one person wrote 1,363 of 1,446 commits; about thirty releases since late October; contributions by invitation, with copyright assigned to the project; its CI tests Linux on X11 only.

**Animation next to macOS (D51):** springs, layout animation and continuous animation exist. Missing: shared-element transitions, enter and exit transitions for conditional content, and any blur or material API on Linux. Backdrop blur did work through GTK 4.22's CSS from an escape hatch, on both renderers, for content inside the window.

**Reading:** the most finished and best documented candidate so far, and light. Not a fit: no hot reload, a goal opposite to ours (matching another vendor's look), mandatory libadwaita, and one maintainer who does not take outside contributions.

**A correction to 10.4 and 10.6: the Korean failure is probably a font problem on the test machines, not a bug in the text engine.** Day, which uses GTK's mature text stack, showed the same separated Korean letters. The cause was a fallback font (Droid Sans Fallback) that wins selection for Korean but lacks most syllables; with it excluded, Korean rendered correctly (`results/drive/fonts-nodroid.png`). Both have since been re-run with it excluded, and Korean is correct in both (10.21). The Korean failure in 10.4 and 10.6 is therefore not a defect of those frameworks.

### 10.15 Projects the first search missed (2026-12-14)

A desk survey against the widened goals is in [11-ui-framework-survey.md](11-ui-framework-survey.md). It shortlists four projects for hands-on proofs: Rune, Exact, GPUIX and FerroUI. Three were first published in October or November 2026. Nothing in it was built or run. A proof of Rune is running. Exact stays a candidate, marked down for its UI language (D52).

### 10.16 GTK 4 from Rust with Relm4 (2026-12-14)

A proof on branch `spike/kit-gtk`, in `desktop/kit-spike-gtk/`: GTK 4 through gtk4-rs and Relm4 (an Elm-style layer), with our own theme and no libadwaita in the app.

**What worked:** one binary on GTK's CPU (Cairo), GL and Vulkan renderers at scale 1.5; the basics; SQLite live queries with writes from another process; a 10,000-row virtualised list; every script tested, with right-to-left editing; a layer-shell panel with an exclusive zone; the CPU renderer in a rootless container, where GTK falls back to it on its own; and our look, including live backdrop blur inside a window in about 60 lines.

**Caveats:**

- **Accessibility and agents.** The tree is there by default. Stable ids needed a ten-line workaround that relies on a GTK internal. Check boxes expose no action, focusing a control from outside failed, and reported positions are offset by CSS padding.
- **Text.** Right-to-left fields stay left-aligned. The input method did not work in the test session and the cause was not found, so it is not verified here. (It did work in the React on GTK 4 proof, 10.13.)
- **Developer experience.** Relm4 is an Elm architecture over a widget tree that is built once and then patched: reactive, but not "UI as a function of data" as React is. Lists need GObject row types and factories. No mature React-like layer exists for Rust on GTK.
- **Hot reload.** CSS reloads live in 3 to 9 ms with state kept. Any Rust change, markup included, means rebuild and restart: about 1.3 s, with in-memory state lost and what is in SQLite coming back.

**Measured** with the `desktop/bench` method, CPU renderer:

| | Rust task list | Rust minimal | GTK 4 in C, minimal |
| --- | --- | --- | --- |
| Memory, 800x600, single CPU | 44 MB | 30 MB | 29 MB |
| Memory, 1920x1080, single CPU | 51 MB | 35 MB | 36 MB |
| Each further app, 1920x1080, single CPU | 30 MB | 16 MB | 25 MB |
| CPU to first frame, minimum | 51 ms | 28 ms | 41 ms |
| One-row change in 1,000 rows | 3.6 to 8.6 ms | | |
| Stripped binary | 3.3 MB | 0.66 MB | |

Idle is 0% CPU with no wake-ups, after one fix: an endless CSS animation on a hidden page kept GTK drawing about 50 times a second until it was limited to the visible page.

**Three things to know when running GTK on our OS:**

- Without a GPU, GTK picks its Vulkan renderer on the software driver, at about 208 to 300 MB per app. CPU-only desktops must set `GSK_RENDERER=cairo`.
- On the CPU renderer every frame redraws the whole window; on Vulkan a blinking caret damaged 1 by 20 pixels.
- GTK waits up to 50 s at start when the portal service is installed with no backend.

**Against the widened goals (10.12):**

- **Our style on every GTK app (D49).** Plain GTK 4 apps take our theme completely. libadwaita apps ignore the theme setting; forcing a theme in made GNOME Calculator a hybrid of two looks, with its accent lost and drop-down arrows gone. Only colours and the accent reach libadwaita apps cleanly. Flathub apps bring GNOME's runtime, not ours. So a GTK theme gives third-party GNOME apps our colours, not our look.
- **Reach (D50, desk check).** GTK runs on macOS and Windows but looks foreign there, has no screen-reader support on them, and must ship 40 to 60 libraries by hand. It would be the weakest candidate on those platforms.
- **Animation (D51).** CSS transitions and keyframes, stack transitions, a frame clock, and a scene graph with 3D transforms and blur. Missing next to macOS: automatic animation of layout and state changes, interruptible springs (those are in libadwaita), shared-element transitions, and animation that runs in the compositor.

**Not tested:** a real GPU, a screen reader speaking, hot-patching Rust code, and whether GTK 4.22 needs newer libraries than our base provides.

**Reading:** the most complete and cheapest candidate at run time, and low risk for the shell and our own apps on Linux. Weakest on developer experience and hot reload among the candidates that work, and a poor fit as the cross-platform framework of D50.

**Fonts.** This proof also found Korean broken by the fallback font, confirming 10.14. Our font configuration should prefer Noto CJK over Droid Sans Fallback, or not ship the latter.

### 10.17 Native Shell (2026-12-14)

A proof on branch `spike/kit-nsh`, in `desktop/kit-spike-nsh/`. Native Shell (NSH, github.com/longbridge/nsh, Apache-2.0, version 0.9) runs apps written in TSX with Tailwind classes and signals on an embedded JavaScript interpreter, extended with Rust modules. On Linux it draws its own controls inside GTK 4, and uses real GTK widgets for text inputs.

**What worked** on its GTK 4 backend: the window at scale 1.5 on both GTK renderers; the basics; a SQLite task list through a Rust module we wrote (about 180 lines; NSH has no SQLite), where only the changed row is rebuilt and a write from another process shows within 113 ms; a 10,000-row list; every script tested with right-to-left editing; an NSH view inside our own layer-shell window as a top panel, in about 40 lines of Rust; the CPU renderer in a rootless container; rounded corners, soft shadows, transitions and continuous animation.

**Developer experience.** Components run once and read signals, as in Solid, with React Native style props (`testID`, `accessibilityLabel`) and Tailwind `class` strings. Of everything tested it is the closest to the React-like experience D41 asks for.

**Hot updates.** A saved edit is ready in about 50 ms and on screen 21 to 41 ms after a keypress or a click on its "Update ready" button; it does not apply by itself in the desktop dev host. State at module level survives. State inside the edited component, typed text included, resets. A Rust module change is a rebuild: 2.7 s incremental for a small crate, and 1 m 40 s to 2 m 7 s to re-link the packaged runner.

**Measured** with the `desktop/bench` method on packaged release apps, GTK's CPU renderer, single-CPU configuration:

| | Task list | Minimal app, prebuilt full runner |
| --- | --- | --- |
| Memory, 800x600 | 47 MB | 69 MB |
| Memory, 1920x1080 | 61 MB | 82 MB |
| Each further app, 800x600 | 15 MB | 19 to 21 MB |
| CPU to first frame, minimum | 38 to 47 ms | 43 to 53 ms |
| One-row change in 1,000 rows | 3 to 9 ms (virtualised), 22 to 30 ms (all rows) | |
| What ships | 20 MB runner | 59 MB runner, which links WebKitGTK |

Idle is 0% CPU. As with every GTK candidate, GTK's default renderer without a GPU costs about 300 MB per app, so CPU-only desktops must force the CPU renderer.

**What a TSX app cannot do without Rust:** SQLite or any embedded database, D-Bus and portals, Node built-ins and native addons, file watching, and work on other threads. It can use files, network, child processes, crypto, compression and a small key-value store, each behind a declared permission. npm packages work only if they need neither Node built-ins nor the DOM. The JavaScript engine is an interpreter with no JIT.

**Gaps and bugs:**

- Control ids do not reach the accessibility tree on GTK (they do on its GPUI backend). Acting on controls from outside worked by role and label.
- Blur behind translucent panels is not drawn on Linux.
- The input method was not verified either way.
- After a build error the dev host showed a blank window over the app that swallowed clicks.
- A TSX-only app on aarch64 gets a prebuilt runner that links WebKitGTK.
- Its GPUI backend runs but is not usable for us: it cannot be packaged, text was wrong in two scripts, and one spinning square used about four CPUs on software rendering.

**Against the widened goals (10.12):**

- **Our style at platform level (D49).** It cannot come from the OS: NSH draws its own controls and clears GTK styling from the few GTK widgets it uses. What works is a design system: our theme tokens and a styled component library on NSH's unstyled components, injected by our own app runner. An app that hard-codes colours would not follow it. A platform backend of our own is not realistic: the existing ones are 60,000 to 109,000 lines each against an interface that changes every release.
- **Reach (D50, desk check).** The macOS and Windows backends are larger and better tested than the Linux one. An app carries its own design everywhere.
- **Animation (D51).** Close to SwiftUI in scope, declarative, and run without JavaScript on each frame: spring entrances, animated reordering, a card opening into its detail, a spring sheet and a blur filter were built on Linux, with CPU back at zero afterwards.
- **Agents and accessibility (D51).** A drivable tree for every app with no developer effort; stable ids missing on GTK.

**Maturity:** two months old, about a hundred commits a day, funded by one company for its own apps, core design notes private, every minor release from 0.5 to 0.9 broke something, no aarch64 CI. It welcomes pull requests written by coding agents. No telemetry.

**Not tested:** a real GPU, a screen reader speaking, what stalls when JavaScript is busy, macOS and Windows, and building NSH itself from source.

**Reading:** the closest match to the developer experience asked for, with animation to match, at a memory cost between Dioxus and React on Bun. The risks are its age and pace, the lack of SQLite and system access from TSX without Rust, and that our look would be a design system and not something the OS imposes.

**A Linux backend without GTK (desk work on the 0.9.0 source, after D54).** Feasible, and large.

- **What a backend implements:** four interfaces. The engine sends batches of 44 kinds of mount item and 68 commands; the backend supplies a text engine and sends input back. The reactive engine, layout, Tailwind, animation timing, scroll physics, list virtualisation, the text-editing model and the JavaScript host are platform-neutral, about 700,000 lines.
- **No shared drawing layer.** Each backend maps nodes onto its own toolkit. The Windows and GPUI backends keep a retained tree of plain structs and paint the whole tree, with Direct2D and with GPUI. That pattern is what a self-drawn backend on Wayland needs; only the painter changes.
- **Starting point:** the GPUI backend, not the GTK one. It already has the retained tree, its own text engine and editor, accessibility through AccessKit, and input logic largely shared with the Windows backend. About 85% of the GTK backend is GTK-specific.
- **Size:** an estimated 45,000 to 65,000 lines including tests: tree, input and scrolling 15,000 to 20,000; a painter on Vello with a CPU path 10,000 to 14,000; text engine, editor and input methods 8,000 to 10,000; Wayland windowing 6,000 to 9,000; popups, menus and portals 4,000 to 6,000; accessibility 2,000 to 3,000; dev host and tests 2,000 to 3,000. Blur behind panels and blend modes would be extra work of ours.
- **Effort:** an estimated two to three months for three or four coding agents with review, to reach what our own apps use, without web views or video. This is an estimate from reading code, not from building anything.
- **Keeping up:** the named interfaces barely changed between 0.7.0 and 0.9.0, two weeks apart, but what flows through them did: the Linux backend grew from 47,000 to 61,500 lines in that time. NSH's own advice is to pin a version and re-release a platform for every NSH release. That is a permanent cost.
- **Upstream:** out-of-tree platforms are the supported route, as a separate program its command-line tool calls. A new platform in its own repository is unlikely to be accepted. The core's design record is in a private repository.
- **Why its GPUI backend misbehaved in our test:** it cannot be packaged by upstream policy (it is for embedding only); the right-to-left field bug is in NSH's own editor; the CPU use is GPUI on software rendering, which has no CPU renderer.

**Text on macOS (D53), read in the source:** text inputs are real AppKit controls, `NSTextField` for one line and `NSTextView` for several, with NSH drawing only the decoration around them. Plain labels are drawn text.

### 10.18 Where the candidates stand after D52 to D55 (2026-12-14)

| Candidate | Status | Why |
| --- | --- | --- |
| GTK 4 from Rust (10.16) | Out | Depends on GTK (D54) |
| React on GTK 4 (10.13) | Out | Depends on GTK (D54) |
| Day (10.14) | Out | Depends on GTK and libadwaita (D54); no hot reload |
| GPUI (10.3) | Out | Cost without a GPU; weakest hot reload and text |
| Native Shell (10.17) | In, conditionally | Only with a Linux backend we write (D54): an estimated 45,000 to 65,000 lines, then a permanent cost to follow upstream. Meets D53: real native text controls on macOS |
| Dioxus Native on Blitz (10.6) | In, behind Rune | Draws everything itself. `rsx!` meets D52 only partly (10.21); farthest from D53 on macOS, with no way to host a native field; no blur; real-GPU speed unknown |
| Xilem on Masonry (10.4) | In | Draws everything itself; lightest. No hot reload, no animation system |
| Rune (10.20) | In; strongest on Linux | Everything in the demo worked, no GTK, richest motion, a TypeScript-driven prototype works. Risks: eight weeks old, 3.1 million lines, takes no pull requests. Open: real-GPU speed, a native text field on macOS |
| Exact (10.19) | Out as a framework; kept as a design reference | Views can only be written in its own language (D52), and TypeScript runs only on an embedded engine. Fastest start-up measured; meets D53 |
| FerroUI, GPUIX (spec 11) | Not yet tested | |

**Text on macOS (D53), from [12-text-input-on-other-platforms.md](12-text-input-on-other-platforms.md), desk research:** Native Shell and Exact use real native text controls there. Rune, Dioxus Native and Xilem draw their own fields; Rune's implementation of the system's text-input interface is partial, and the other two rely on placeholder code in the windowing library. A self-drawing framework can meet D53 by placing a real native field inside its surface. Rune already has a mechanism for hosting native views; Dioxus Native and Xilem have none.

Every measurement so far used CPU rendering in a virtual machine. With speed now the thing to optimise (D54), the remaining candidates need measuring on a real GPU (Q66) before the choice.

### 10.19 Exact (2026-12-14)

A proof on branch `spike/kit-exact`, in `desktop/kit-spike-exact/`. Exact (github.com/expo/exact, MIT) compiles views written in its own language, Contract, to a plan run by a Rust VM, with logic in TypeScript on an embedded Hermes engine or in Rust. Each platform has its own host: real AppKit controls on macOS, and on Linux a painted host on winit, Vello, tiny-skia, Parley and AccessKit, with no GTK anywhere.

**What worked on Linux:** more than its README's "a window, painting, basic input" suggests. Every step of the demo except the layer-shell panel: the window at scale 1.5 on its GPU and CPU painters; the basics; a SQLite task list and a virtualised 10,000-row list; every script, right-to-left editing and a Pinyin input method; rounded corners, shadows, gradients, transitions, a spring, a layout transition, keyframes and backdrop blur; the CPU painter in a rootless container.

**Measured** with the `desktop/bench` method, CPU painter (a development build at full optimisation without link-time optimisation):

| | Minimal app | Task list |
| --- | --- | --- |
| Memory, 800x600, default / single CPU | 63 / 42 MB | 90 / 52 MB |
| Memory, 1920x1080, default / single CPU | 67 / 47 MB | 99 / 57 MB |
| Each further app, 800x600, single CPU | 10 to 12 MB | 15 to 17 MB |
| CPU to first frame | 22 ms | 19 ms |

- **Start-up is the fastest of any candidate.**
- **It ships an 80 MB binary** that links only the C and C++ runtime libraries.
- **No partial repaint on Linux:** every change redraws the whole window. An animation frame costs 13 to 17 ms on the CPU painter; scrolling costs 3 ms of CPU per frame.
- **Its GPU path on software rendering is costly** (about 410 MB, 73 to 175 ms per animation frame) and reads every frame back from the GPU to hand it to the compositor through shared memory. Not measured on a real GPU.
- **Idle:** no frames and about no CPU for the minimal app.

**Hot reload** of a Contract edit: 0.6 to 0.8 s from save to new pixels, with state kept in nine of nine runs. The host's own reload is about 4 ms; the rest is the compiler process. Hot reload of TypeScript logic was not tested.

**Agents and accessibility.** The accessibility tree on the live window was the best seen in any proof: our ids, correct roles and names, text-field contents, and click, set-text and focus all working from outside. Its own agent driver ran all ten operations, but only against a headless copy of the app with its own data, not the user's window; its `verify` and `check` commands are not supported on Linux.

**What rules it out as our framework:**

- **Views must be written in Contract.** There is no TSX or React path, and the project's stated policy is against one. A TSX front end compiling to Exact's plan format is possible in principle, against a format that changes daily and whose design documents are private.
- **TypeScript runs only on embedded Hermes,** with asynchronous calls and no Node or Bun APIs.
- **No live queries:** the SQLite demo polls a version row every half second.
- **No layer-shell surfaces:** its windowing library has none, so a shell panel would need a windowing backend of ours.
- **It ignores the system's font selection rules,** so a platform cannot steer fonts through them.

**Worth borrowing as designs:** the agent driver's vocabulary (tree, screenshot, tap, type, state, layout, logs, clock, prefer, perf), real native controls on macOS inside an otherwise self-drawn design (the pattern D53 asks for), data shapes checked at compile time across views and logic, and reloading a compiled plan with state kept.

**Reading:** a strong engineering reference and the fastest starter, but not adoptable under D52: there is no way to write its views in TSX or Rust.

### 10.20 Rune (2026-12-14)

A proof on branch `spike/kit-rune`, in `desktop/kit-spike-rune/`. Rune (github.com/anomalyco/rune, MIT) is a Rust framework that draws everything itself: one state struct, a pure `view` function built from builder methods, its own GPU renderer with a CPU painter, and its own text, layout and animation.

**What worked on Linux:** every step, including the places where earlier candidates broke.

- Window, input and scale 1.5 on both painters; the basics; SQLite live queries with only the changed row rebuilt; a virtualised 10,000-row list.
- **Text:** every script, Korean included; right-to-left editing with the field aligned right; a Pinyin input method with its candidate window under the caret.
- **Shell panel:** a layer-shell panel with an exclusive zone and a popup, with no windowing code of ours.
- **Motion:** springs, layout animation, a transition between screens, continuous loops, and backdrop blur over its own content, which also works on the CPU painter. Its model (springs, enter and exit transitions, shared-element transitions, materials) is the closest of any candidate to SwiftUI's. Blur of what is behind the window needs a compositor protocol and was not tested.
- **Accessibility and agents:** roles, names, text-field contents, actions and setting a field's text all worked from outside. Its own tools give headless screenshots, a tree dump and an inspection socket with a semantic tree and actions: the shape we planned to build. One bug: an action on an overlay window failed through that socket.
- **No GPU:** in a rootless container with no devices it fell back to the CPU painter by itself.
- **No GTK:** none in its 295-crate dependency graph; the binary links only the C runtime (D54).

**Measured** with the `desktop/bench` method:

| | Minimal app | Task list |
| --- | --- | --- |
| Memory, CPU painter only, 800x600, default / single CPU | 64 / 34 MB | 84 / 52 MB |
| Memory, as shipped on a machine with no GPU | 168 / 113 MB | 191 / 130 MB |
| Memory, GPU path on software rendering | 256 / 188 MB | 285 / 204 MB |
| Each further app, CPU painter only, 800x600, single CPU | 9 MB | 10 to 14 MB |
| CPU to first frame, CPU painter | 10 ms | 25 ms |
| One-row change in 1,000 rows | | 5 to 17 ms |

- **As shipped it loads a software GPU device it never uses** on a machine with no GPU, costing about 100 MB. A setting (`RUNE_CPU_FIRST=only`) avoids it; our platform would set that for GPU-less desktops.
- **Idle** is 0% CPU with 2 to 4 wake-ups a second. The CPU painter repaints only changed regions.
- **Continuous animation** ran at about 30 fps on the CPU painter (the cause of the cap was not traced) and about 55 fps on software Vulkan. **No real GPU was available,** so nothing here says how it performs on one.
- **It ships** a 37 to 39 MB binary with default features.

**Hot reload** (through the Dioxus command-line tool's hot-patching): a style edit 1.0 to 1.2 s, a handler edit about 0.65 s, both patched in place with state kept. A new state field or a change in a library crate forces a restart: 9 to 17 s, with state lost unless the app implements an opt-in save and restore.

**Developer experience in Rust.** Builder methods, not a macro, so the editor's completion and type checking work (D52). There is one global state struct and no component-local state; memoisation is added by hand. The editor's language server took 26 s to be ready and about 6.5 GB of memory, because it indexes all of Rune.

**Driving Rune from TypeScript (the owner's question): yes, and a prototype works.** A TypeScript `view(state)` in an ordinary Node or Bun process sends its tree to a Rune host and receives events (`ts/app.ts`, 90 lines; `app/tshost`, 148 lines).

- Tree on screen in 64 ms from Node and 24 ms from Bun. The script process adds 79 MB (Node) or 35 MB (Bun).
- **Animation kept running at the same rate while JavaScript was blocked for two seconds,** because springs and loops live in the Rust host.
- What survives the indirection without JavaScript on each frame: springs, enter and exit transitions, loops, shadows, gradients, blur, text editing and input methods, scrolling, accessibility ids, shared-element transitions. What needs design on the Rust side: virtualised lists, gesture-driven animation and custom painting.
- A product layer is estimated at two to three months for one engineer: a native addon running Rune on the main thread and the JavaScript engine on another, a React reconciler or a signals runtime, Tailwind-style classes mapped to Rune's builders, generated types, and hot reload. This is an estimate.
- Rune also has its own sandboxed JavaScript interpreter with a JSX transform and about 80 props, richer in Rune features than its embedding protocol, but with no npm or Node APIs.

**Text on macOS (D53, read in the source, nothing built):** fields are self-drawn, with spell check, text replacement and dictation wired to the system's services. A native text control can be hosted inside a Rune window through its native-view mechanism, which its own tests exercise with a native text field. We did not try it.

**Our style (D49):** themes are JSON tokens plus a component library; our look would be a theme crate and a component crate every app depends on. Nothing makes every Rune app follow a system theme by itself.

**Offline build:** following its documented path, 406 crates vendored (517 MB) and a check passed with no network. A full release build and a BuildStream element were not tried.

**Maturity and risk, which is where the cost lies:**

- Eight weeks old; about 3.1 million lines of Rust, written almost entirely by coding agents under two people; about 450 commits in 36 hours; no releases.
- **It takes no pull requests.** A fix is a request by issue. Issues from outside were closed within about an hour on the day sampled, but nothing obliges that.
- It carries patched forks of the windowing library (about 11,900 changed lines), the GPU layer, the text engine and the accessibility library.
- Adopting it means pinning a revision and keeping our own fork on a fast-moving base.
- Quality where we touched it was high: the APIs worked as documented.

**Not tested:** a real GPU; macOS and Windows; scrolling and resize frame times; where CPU time goes; whether scroll position and running springs survive a hot patch; a screen reader speaking.

**Reading:** the most complete candidate on Linux and the richest graphically, with no GTK, a first-class CPU path and agent tooling already in the shape we want. It is also the riskiest dependency: very young, very large, machine-written, and closed to outside patches.

### 10.21 Editor support inside `rsx!`, and the Korean failure settled (2026-12-14)

On branch `spike/editor-support`, in `desktop/editor-support-check/`.

**Does Dioxus's `rsx!` macro meet D52's bar (autocomplete and type checking inside it)? Partly.** The Rust language server (rust-analyzer 1.100.1) was driven by script over the Dioxus proof's code, with a builder-style view with no macro as the baseline.

- **Completion works** for element names, attributes filtered per element, event handlers, component names, props, and ordinary Rust inside the macro. It fails in two places: a new child element under an element that already has attributes, and variables inside format strings.
- **Hover and go-to-definition** work for elements, components and Rust expressions, and are noisy or imprecise for attributes, events and props.
- **Type checking catches every mistake, but only on save.** Misspelt attributes, elements and props, type errors and syntax errors were all reported at the exact token, 0.4 to 3.6 s after saving. Nothing inside the macro was flagged while typing, syntax errors included. A wrong prop type was reported on the whole forty-line block, with misleading extra errors.
- **Rename:** a component renames safely. Renaming a prop from its use inside `rsx!` missed a use and left code that did not compile.
- **Formatting:** the standard Rust formatter does not format `rsx!` contents; Dioxus's own formatter does.
- **Cost:** 3.5 to 3.8 GB of memory for the language server on the Dioxus workspace, and about four minutes for its first start on a cold cache.
- **Class names** in the `tw!` macro of 10.10 get no completion; an unknown class is reported on save.

One limit on this result: in the scripted setup the language server's own as-you-type type errors stayed silent in plain Rust too, baseline included, and the cause was not found. So "nothing while typing" may partly be the test client. A real editor session was not run.

Compared with TSX in a TypeScript editor, a developer loses errors while typing, the right location for a wrong prop type, readable messages, some completions, a safe prop rename, and any help with class names. Whether that passes D52 is the owner's judgement.

**The Korean failure is a font problem, confirmed for Dioxus and Xilem.** With the fallback font Droid Sans Fallback excluded, by either of two methods, Korean rendered correctly in both. The mechanism: that font has all the separate Korean letters but 3 of the 11,172 syllables, the system's configuration ranks it above Noto Sans CJK, and the text engine accepts a font that covers a syllable's decomposed form. Syllables without a final consonant decompose into two letters it has, so it is chosen and draws them apart. Our platform should not ship that font, or should rank it below Noto CJK.

### 10.22 React and Tailwind on Rune (2026-12-15)

On branch `spike/react-rune`, in `desktop/react-rune-spike/`. The owner asked for "a PoC of a TypeScript layer … that would use actual React + Tailwind", with the Tailwind classes turned into Rune's own style properties by the compiler at build time.

**It works.** Unmodified React 19 (`react-reconciler`) drives a retained tree in a Rust host built on Rune's public API. Rune itself was not patched. The layer is about 4,900 lines.

**How it is built**

- **One process, two threads.** A Node-API addon (40 MB, about 1,200 lines of Rust) runs Rune's event loop on the process's main thread, which is what macOS requires; the app (React, live queries) runs in a worker thread. The cost is a second JavaScript isolate that only waits.
- **A patch protocol** between the two: nine operations (create, patch props, set text, set input value, insert or move, remove, focus, blur, scroll to) and eleven events, documented on its own so that another renderer library can target it. An unchanged subtree is reused through Rune's memoisation.
- **One runtime-specific module** for Node and Bun; a third runtime must provide addon loading, a second thread, a synchronous SQLite, a file watcher and timers.
- **Elements:** `<view>`, `<text>`, `<input>`, `<scroll>` and a virtual list; `testID`, `role` and `aria-*` props become Rune's key, role and label, so the accessibility tree carries stable ids.
- **Controlled text inputs** use a sequence number so a slow JavaScript answer cannot overwrite newer typing: 200 characters typed with no delay lost none, on both runtimes.

**Tailwind at build time**

- Tailwind v4's own engine resolves each class to CSS declarations during the build; a table maps the declarations onto Rune properties. The transform is offered as a Vite, an esbuild and a Bun plugin. The app ships constant style objects hoisted to module level and a 1 KiB merge function; there is no CSS engine and no class parsing at run time.
- A class Tailwind does not know is a build error with file, line and column. A class Rune cannot draw is a warning that says why. Classes assembled at run time get a warning and a lookup table built from the module's strings.
- `hover:`, `active:` and `focus:` become Rune's own paint states, with no re-render. `dark:` and the breakpoints are resolved in Rust: switching to dark ran no React render and one Rust view pass of 0.44 ms.
- **Coverage,** over the 23,700 classes Tailwind's editor extension completes. Mapped: flex layout, spacing, sizes, colours, gradients, radius, borders, one shadow, opacity, type size, weight and leading, `transition` and `duration-*` (as springs), translate, scale, rotate, `blur` and `backdrop-blur`, plus our own utilities for springs, enter and exit, and loops. Not mapped because Rune does not draw them: masks, blend modes, filters other than blur, SVG. Not mapped because they rely on CSS selectors: `space-*`, `divide-*`, `peer-*`; `group-hover:` works partly. Not mapped yet though Rune has them: grid, per-side borders, radial gradients, fractional insets.
- The editor story (class completion in `className` and inside a `cn(...)` helper) was checked on paper only.

**Measured** (CPU painter, aarch64 VM; "one arena" sets one malloc arena but, unlike the `single` configuration of `desktop/bench`, does not pin to one CPU, so the comparison with earlier tuned figures is approximate)

| | Node 26 | Bun 1.4 | Pure-Rust Rune | React on Blitz (Node / Bun) |
| --- | --- | --- | --- | --- |
| Memory, one app, 800×600, default / one arena | 141 / 101 MB | 129 / 92 MB | 84 / 52 MB | 79 / 64 MB |
| Each further app, default / one arena | 72 / 31 MB | 65 / 29 MB | 38–43 / 9–14 MB | 22 / 15–17 MB |
| CPU to React's first frame (min) | 152 ms | 131 ms | 25 ms | 85 / 76 ms |
| One-row change in 1,000 rows, CPU (median) | 19 ms | 38 ms | 5–17 ms | 19–27 / 22–30 ms |
| Click to new pixels, median / worst of 30 | 3.4 / 5.3 ms | 3.6 / 6.7 ms | not measured | not measured |
| Idle wake-ups per second | 4.4 | 95–104 | 2–4 | 0 / 100–150 |

- A one-row change sends one operation of 54 bytes and re-renders one component. Of its 19 ms on Node, about 14 ms is Rune laying out and painting; React's commit is 0.2 ms and the bridge 0.07 ms.
- An idle runtime with one worker thread is 51 MB on Node and 36 MB on Bun; the JavaScript heap of the demo is 6 MB and 3 MB. The runtime, not React, is the memory cost. As shipped, without `RUNE_CPU_FIRST=only`, Rune's unused software GPU device adds about 110 MB per app on a machine with no GPU.
- glibc's per-thread malloc arenas add about 40 MB to each further app; `MALLOC_ARENA_MAX=1` removes most of it. This applies to every Rune app.
- Frames never stopped during a two-second JavaScript block.
- On Bun the JavaScript thread does about five times Node's work per interaction; the cause was not traced.
- What ships: the 40 MB addon, a 177 KiB bundle (139 KiB of it React), and the runtime (Node 153 MB, Bun 107 MB).

**Hot reload** through Vite with React Fast Refresh, host never restarted: 11 to 27 ms from save to frame for a class edit, a handler edit and a shared-component edit, all with state kept; a new `useState` remounts that component, as Fast Refresh does everywhere. The earlier React proof on Blitz had a 153 ms median.

**Data.** `useLiveQuery` on SQLite in the JavaScript process (`node:sqlite`, `bun:sqlite`), on the pattern of spec 10. A write from another process reached the screen in 12 ms (Node) and 32 ms (Bun).

**Code on the UI thread (Q74).** Declarative bindings were built: a scroll offset or a drag position becomes a named value in the host, and props map it through an interpolation onto opacity, scale, rotation, blur or offset each frame, in Rust. A scroll-linked header and a drag-driven spring ran with no React commit and no event to JavaScript. An interpreter on the UI thread for general worklets was not built or measured.

**Not done or not verified**

- An `<image>` element; rich text spans; overlays, popups and further windows; Rune's component library; variable-height virtual rows; events with React DOM semantics (bubbling, `preventDefault`).
- The React Compiler: it is a Babel plugin and both pipelines use oxc and esbuild.
- Nothing was run on macOS.
- The agent's estimate from this proof to a layer for outside developers is four to six months for one engineer, of which a component library in our style is four to eight weeks.

**Questions this raises for the owner:** whether 30 to 70 MB more memory per app than pure-Rust Rune is acceptable for TypeScript apps, or whether to pursue a shared runtime, a native launcher that removes the second isolate, or a lighter engine; Node or Bun as the default; and whether a Tailwind subset with build warnings is acceptable as the styling story.

### 10.23 Rune on macOS: native fields, accessibility, bounce scrolling (2026-12-15)

On branch `spike/macos-rune`, in `desktop/macos-rune-spike/`. Built and run natively on an Apple M5 Mac (macOS 27) at the Rune revision of 10.20, with Rust 1.99.1. Nothing in Rune was patched. This is the first time a candidate ran outside the Linux VM and on a real GPU, but it is Apple's GPU and macOS, so it does not answer Q66 for Linux.

**One limit on this run.** Part-way through, every window the job opened landed on a desktop Space that was not active (the owner was working full screen). macOS draws no frames for such a window, so frame rates, CPU per interaction, the cost of many hosted fields and the accessibility tree as seen from outside the process were not measured. The job may not send input, change settings or capture the screen on the owner's machine, so nothing below was tried by hand with dictation, an input method, VoiceOver or Voice Control; by-hand checklists are in the proof's README.

**Build and run**

- Our Linux demo needed one change: its database file watcher used inotify and now uses kqueue. A from-scratch build took 10 min 26 s on four cores; the demo binary is 37.7 MB and links only system frameworks. It draws through Rune's own Metal backend.
- Memory (macOS footprint, minimum / median): minimal app 49 / 52 MB; task list with 1,000 rows 67 / 71 MB; each further instance costs the full footprint again. CPU to first frame: 64 ms minimal, 73 ms task list (minimum, on a loaded machine). Idle: 0% CPU and at most 0.3 wake-ups a second.
- **The React and Tailwind layer of 10.22 runs unchanged** on Node 26 and Bun 1.4: no change to its code, and the addon built as it was. First frame in 80 to 140 ms; a Fast Refresh edit on screen 95 ms after saving; about 250 MB footprint after visiting every tab; a write from another process on screen in about 75 ms. The window is a plain `node` process, so the Dock shows "node".

**Native text fields (D53)**

- `NSTextField`, `NSSecureTextField` and `NSTextView` were hosted in the Rune window through `El::native_view`, bound both ways to Rune state by about 130 lines of bridge code, and styled to Rune's theme.
- Verified in the running app while the window was visible: typing updates state; a state change updates the field without moving the caret; selection maps both ways; Return submits; Tab and Shift-Tab move between Rune-drawn and AppKit fields in a sensible order; the field is clipped by a Rune scroll view, follows a spring frame by frame and follows a fading parent.
- Limits found: under a transformed parent the scale is applied to the field's frame only and rotation is ignored; a Rune popover or backdrop blur passing over a field cuts it out instead of covering or blurring it; hosted views are placed only when a frame is presented, so in a covered window they cannot be focused; each field costs about 1.7 MB and one or two threads.
- Read from code, not tried by hand: the hosted fields get password AutoFill, the Services menu, Writing Tools and AppKit's text menu, which Rune's own field lacks.

**Native controls beyond text.** `NSSwitch`, `NSSlider`, `NSButton` and `NSPopUpButton` were hosted the same way, about 80 lines in all plus 10 to 15 lines of view code each. The same limits apply. The proof's README sketches a "native on macOS, drawn on our OS" component in Rust and in TSX.

**Accessibility on macOS (D56).** The tree macOS would hand to assistive technology was dumped from inside the process through the `NSAccessibility` protocol, for every screen, and compared with a plain AppKit window.

- **As shipped, Rune exposes a real tree**: correct roles for buttons, tabs, switches, sliders, headings, lists, scroll areas, text fields and password fields; labels and values; our stable ids as accessibility identifiers; for text fields the value, the selection and eight of the nine parameterised text attributes AppKit's own field has. Press, increment, set value, set selection, focus and scroll-to-visible worked when called in-process, and value and text-change notifications were posted.
- **Gaps:** a hosted AppKit view's element is appended after all of Rune's elements, so it is read out of order; the virtualised list exposes only its mounted rows, with no count or position; there is no show-menu action and no pop-up role; the slider's value cannot be set; the tree is built only once an assistive client asks; no focus-change notification was seen, probably because the app was never active. Each Rune item is a small change in Rune or its AccessKit fork, which means a request to Rune's owner or a patch we carry.
- **In our own layer:** the React host wraps every `<view>` in a group with a generated id; layout-only views should be marked as ignored.
- The tree as seen from outside (the path VoiceOver uses) and VoiceOver itself were not checked.

**Bounce scrolling.** The owner asked whether Rune can match macOS's bounce in lists, and whether to use a native scroller.

- As shipped on macOS, AppKit's momentum drives the coasting but the offset is clamped: a list stops dead at both ends. Scroll bars follow the system's style.
- With Rune's own machinery switched on (`trackpad_momentum(true)`), there is no doubled momentum, and the edge resistance follows the publicly known iOS law (coefficient 0.55, but over a fixed 300 pt, not the view's size). Fed a synthetic trace in-process, a flick into the end kept stretching for the whole momentum phase (122 pt at 0.73 s) and then sprang back in 0.49 s, where AppKit gives a short bounce and ignores the remaining momentum. A slow pull and hold should feel close. No AppKit curve was measured: an `NSScrollView` ignored synthetic events sent in-process.
- Matching AppKit needs a few dozen lines inside Rune (momentum marked reliably, and a bounce that ends the momentum). A real `NSScrollView` as the scroll driver was analysed and not built: it would fight Rune's clamped offsets, its hit testing and its own keyboard and accessibility scrolling. Native Shell, for comparison, also keeps its own scroll offsets and bounce on macOS.
- Launch modes `scroll-rune`, `scroll-bounce` and `scroll-appkit` let the owner compare by hand.

**Kept outside the project folder: nothing.** Everything is under the gitignored `build/macos-rune/` (9.3 GB, of which 7.6 GB is build output). One slip was caught and undone by the job: an optional npm package ran `node-gyp`, which downloaded Node's headers into a cache folder in the home Library (64 MB); it was deleted and the scripts now keep that cache in `build/`.

### 10.24 React on Rune: the optimisation round (2026-12-15)

On branch `spike/react-rune`, in `desktop/react-rune-spike/opt/`. The owner's plan after 10.22: "see if optimization are possible through using another JS runtime, or using another React replacement lib, or using the React Compiler." Measured in the same Linux VM, CPU painter, 800×600 unless stated. The host Mac was busy, so comparisons come from interleaved rounds; single runs are comparable only within about a factor of two.

**The runtime is the cost, not React.** React's own start-up work is under 10 ms and its heap 3 to 6 MB. Where the proof's start-up CPU goes on Node (about 100 ms): Rune 20 to 25 ms, Node's boot and its two isolates 40 to 50 ms, the bundle 5 to 7 ms, React's first render and commit about 4 ms, SQLite 1.5 ms. Where the memory goes: with glibc's default allocator, 45 to 61 MB of every app is per-thread malloc arenas, pure Rune included; with one arena, V8 or JavaScriptCore still hold 15 to 16 MB of private memory, against 1.2 MB for QuickJS-ng.

| Variant | One app, default / one arena | Each further app, default / one arena | Wall to first frame | One-row change in 1,000, all / JavaScript | Idle wake-ups per second |
| --- | --- | --- | --- | --- | --- |
| Pure-Rust Rune demo | 71 / 40 MB | 44 / 12 MB | 25 ms CPU (10.20) | 5–17 ms all (10.20) | 2–4 |
| React on Node, the proof's design | 121 / 79 MB | 79–85 / 34–37 MB | 53–73 ms | 16.5 / 4.8 ms | 4 |
| React on Bun, the proof's design | 127 / 89 MB | 65 / 26–27 MB | 47–60 ms | 17.2 / 3.3 ms | 87 |
| React on Bun, best found | 83 MB (arena set) | 21–22 MB | 50 ms | 20 / 3.8 ms | 6.5 |
| React on Node, best found | 94 MB (arena set) | 25 MB | 45–48 ms | 21 / 5.7 ms | 2.6 |
| React on QuickJS-ng embedded in the host | 79 / 40 MB | 50 / 11–13 MB | 33–37 ms | 38 / 29 ms | 2–4 |
| JavaScriptCore embedded (LGPL) | 115 / 47 MB | 64–71 / 25–31 MB | 49 ms | 21 / 5.2 ms | 54–100 |
| Deno, the proof's design | 147 MB | 83–86 MB | 87 ms | 25 ms | 2 |
| libnode with a native launcher (one isolate) | 133 / 92 MB | 67 / 25 MB | 95–98 ms | 18.5 / 5.5 ms | 3 |

The first figures of 10.22 (Node 141 / 101 MB) were taken in a different session of the same VM; proportional set size moves with what else is mapped at the time, so this table's own baseline rows are the ones to compare against.

**Keeping real React on Node or Bun.** Three cheap changes:

- **One malloc arena** (`MALLOC_ARENA_MAX=1`, or set inside the host). Most of the saving, and it applies to pure-Rust Rune apps too.
- **Rune's event loop off the main thread, on Linux only.** A seven-line patch to Rune (winit's any-thread option, behind an environment variable) lets plain `node app.mjs` or `bun app.mjs` run with no launcher and no second JavaScript isolate; 4 to 8 MB per app. On macOS the window must stay on the main thread, so the worker design or the native launcher remains.
- **For Bun, JavaScriptCore's garbage collector on one helper thread.** This removes Bun's idle wake-ups (87 to 6.5 a second) at no measured cost.

Start-up does not move: 45 to 60 ms of wall time and 70 to 100 ms of CPU to React's first frame. V8 flags, a start-up snapshot, a code cache, Bun's `--smol` and Bun's bytecode executable gave no consistent gain; V8's lite mode doubles the JavaScript time per interaction. Bun cannot be embedded (read, not tried). The "five times Node's JavaScript work on Bun" of 10.22 was an artefact of our own probe, which read Bun's heap statistics inside each timed interaction.

**A lighter engine.** QuickJS-ng 0.18 embedded in the Rust host on a second thread, one 40.6 MB binary, runs React and the app's source unchanged: the bundle is built for a different target that swaps the runtime module and compiles in small shims for the few Node modules used. With one arena it measures the same memory as the pure-Rust Rune demo, and reaches its first frame in about half Node's wall time. Its costs: three to six times V8's JavaScript time per interaction (29 against 5 ms on the one-row change, 53 against 27 ms filtering 1,000 rows; about twice the total CPU on small changes and the same on large ones, since Rune's share is unchanged); no Node standard library beyond what the host provides, no npm packages that need it, no native addons, no JIT and no debugger protocol; hot reload is not built on this host. LLRT, txiki.js and Hermes were read about, not measured.

**Two tiers on one source** work already: the same app source ran on Node, Bun, Deno, QuickJS-ng and JavaScriptCore. One bundle for both tiers would need the app to import only a platform module that each tier provides.

**A shared runtime** (several apps in one runtime process) was estimated at 22 to 26 MB per further React app: no better than the best per-process setup, and process isolation is lost.

**React replacements and the React Compiler** (Node, the proof's design):

- **The React Compiler** does not replace `memo` on list rows: without `memo`, all 1,000 row components run on a one-row change, with or without the compiler (the patch is still one operation). It adds 11 KiB, slows dev start from 335 to 856 ms and hot reload from about 20 to about 50 ms, and silently skips components with side effects during render.
- **Preact** (compat) runs the proof's app unchanged and sends exactly React's operations, through a 52-line adapter on a 370-line DOM-shaped bridge. It saves 125 KiB of bundle, 0.6 MB of heap and the most start-up CPU of the three; hot reload keeps state. The saving is lost in a 100 MB process and matters more on QuickJS-ng.
- **Solid** (universal renderer) is not faster here, and its hot reload loses the edited component's state.

**Not checked:** anything on macOS; why the native libnode launcher starts 30 to 40 ms slower; JavaScriptCore's idle activity and its timeouts on the heavier tests; the proof's functional checks on the QuickJS-ng host.

**Questions this raises for the owner:** whether three to six times slower JavaScript per interaction is acceptable for default apps in exchange for pure Rune's memory and half the start-up (a two-tier design), or whether TypeScript apps always run on Node or Bun at about twice pure Rune's memory per further app; which system APIs a light tier must offer; Node or Bun for the full tier; whether to carry the Linux patch to Rune; and whether one malloc arena (or another allocator) becomes the default for all app processes.

### 10.25 Native Shell on macOS, against Rune (2026-12-15)

On branch `spike/macos-nsh`, in `desktop/macos-nsh-spike/`. Native Shell 0.9.0 was built natively on the same Mac and tested with the method and tools of 10.23, so the two remaining candidates can be compared on macOS accessibility (D56) and text (D53). The same limits applied: no visible window (the owner was working full screen), no input sent through the system, nothing tried by hand, no dump from outside the process.

**Build and run.** It builds with the command line tools only. Our Linux demo needed one change, the same as Rune's: the SQLite module's file watcher, from inotify to kqueue. A cold build took about three minutes; the stripped executable is 18 to 19 MB (Rune's demo: 37.7 MB) and links only system frameworks.

**Accessibility.** Every element is a real AppKit view that answers the method-based `NSAccessibility` protocol.

| Element | Native Shell | Rune (10.23) | Plain AppKit |
| --- | --- | --- | --- |
| Button, checkbox, switch | Right role, label, value, press works, our id | Same | Same |
| Tabs | Tab buttons with press and id; the current tab is marked selected, with no value | Tab buttons with a 0/1 value | – |
| Slider | Value, minimum, maximum, increment and decrement; value not settable; no id | Increment and decrement; value not settable | Value settable |
| Select | A combo box with no show-menu action; press opens a panel listing the options, and choosing one worked | No pop-up role | Pop-up button with show-menu |
| Text fields | Real AppKit fields, in their place in the tree, all nine parameterised text attributes, show-menu; no id | Own fields: eight attributes, no show-menu. Hosted AppKit fields: complete, but appended at the end of the window | Nine attributes, show-menu |
| Large list | A scroll area with only the mounted rows, no count, and no scroll action, so unmounted rows cannot be reached through accessibility | A list of mounted rows, no count; scroll-to-visible worked | A table view gives rows and count |
| Layout wrappers | Not in the tree | Not in the tree in Rust; in our React layer every view is a group (ours to fix) | – |
| Order | Follows the visual order | Follows the visual order, except hosted views | – |

- **Other Native Shell gaps:** `testID` does not reach the element on its base input, slider and select components; no announcement was logged for a polite live region; a text value set through accessibility does not reach the app until the next keystroke.
- **Who closes the gaps.** Native Shell's contributing rules accept bug fixes and "better input, focus and accessibility" without an issue first, so its gaps can go upstream. Rune takes no pull requests, so its gaps are requests to its owner or patches we carry.
- **One thing only a person can settle.** Read from inside the process through the older attribute-based interface, every Native Shell view reports as unknown and ignored, while the method protocol shows the real roles. A control with plain AppKit views behaves the same way, so this is AppKit's behaviour and the method view is very probably what VoiceOver receives; it could not be confirmed from outside the process.

**Text (D53).** Inputs were confirmed in the running app as real AppKit text fields (single-line, secure and multi-line), each costing about 30 KB (a field hosted in Rune: about 1.7 MB and one or two threads). Typing, Return and right-to-left input worked through the field editor. Read from code: the Services menu and dictation are available; spelling is switched on only for the multi-line field; no AutoFill content type is set; nothing mentions Writing Tools.

**Scrolling.** Native Shell does not use `NSScrollView`; it keeps its own offsets and reproduces AppKit's behaviour: its own glide on AppKit's curve when momentum begins, a one-twentieth stretch past an edge under the fingers, and a short spring at the end, after which the remaining momentum events move nothing. Its source records its own measurement of `NSScrollView` (a flick into the top at 12.8 pt/ms: 114 pt past, back within a point in 0.58 to 0.63 s), and its formula gives 117 pt and 0.63 s. On the synthetic gesture used for Rune in 10.23, Native Shell's computed bounce is about 13 pt, settled in 0.5 s, where Rune's bounce mode stretched to 122 pt for the whole momentum phase. Native Shell's curve here is computed from its constants, not measured: its scrolling runs on displayed frames and the window was not visible.

**Numbers** (macOS footprint, minimum; the two were not taken in the same state, so treat them as rough)

| | Native Shell | Rune |
| --- | --- | --- |
| Minimal app | 20 MB | 49 MB |
| Task list, 1,000 rows | 33 MB (peak 70 MB) | 67 MB |
| The same, without window surfaces | about 20 and 27 MB | 26–29 and 44–48 MB |
| CPU to first frame, minimal / task list | 116 / 135 ms | 64 / 73 ms |
| Idle | 0% CPU, no wake-ups | 0% CPU, at most 0.3 wake-ups a second |

The first-frame points differ: Rune's is its first encoded frame, Native Shell's the first commit with its content mounted.

**What this changes.** On macOS Native Shell is ahead of Rune on the two requirements the owner has called necessary: its text fields are native without a hosting layer and sit correctly in the accessibility tree, its tree has no reading-order problem, its bounce already matches AppKit's, and its gaps can be fixed upstream. Rune is ahead on start-up CPU and has a scroll-to-visible action. Neither has been heard through VoiceOver. On Linux the position of 10.18 stands: Native Shell needs a new backend without GTK (D54), and its TypeScript runs on an embedded engine without Node's APIs, where 10.22 and 10.24 showed real React on Node, Bun or QuickJS-ng on Rune.

**Left outside the project folder by the macOS runs:** Rune writes a Metal pipeline cache to a `rune` folder in the home Library's cache folder (1.9 MB); the Rune job did not report it. Everything else is under the gitignored `build/macos-nsh/` (3.5 GB) and `build/macos-rune/` (9.3 GB).

### 10.26 React on Native Shell (2026-12-15)

On branch `spike/react-nsh`, in `desktop/react-nsh-spike/`. A time-boxed proof of whether unmodified React can drive Native Shell 0.9.0, asked for by the owner when neither remaining candidate met every requirement. Built in the Linux build machine on Native Shell's GTK backend; the JavaScript layer is the same on every platform.

**Result: it works, and the reconciler is the easy part.** React 19.3 with `react-reconciler`, unmodified and without polyfills, runs on Native Shell's embedded QuickJS engine and drives its renderer through `nsh:rt`, the internal module its compiled JSX calls. Native Shell was not patched. The host config is about 250 lines (about 400 with two bridges).

- **Verified by running** (headless and on GTK through the accessibility tree, with screenshots): a counter; a controlled text field with no character lost in 200 typed at full speed; a keyed list with add, remove, reverse, rotate and a one-row change; a tab switch; Native Shell's Tailwind `class` on every element; Native Shell's own virtualised list holding 10,000 rows rendered by React; one of its Rust base components inside the React tree.
- **Two gaps in `nsh:rt`:** no way to remove a node and none to set a text node's text. Both were worked around (a text change then costs 6 operations where Native Shell's own code sends 1). A 41-line patch to Native Shell adds both and brings the count to 1; it is kept as a patch file and was run headless only.
- **Cost against Native Shell's own signals** (headless trace, three interleaved rounds):

| | Signals | React |
| --- | --- | --- |
| One-row change in 1,000 rows, JavaScript time | 0.07 to 0.10 ms | 2.4 to 2.8 ms |
| Mounting 1,000 rows, JavaScript time | about 1.5 ms | 10 to 12 ms |
| Native commit for that mount | about 5 ms | about 5 ms |
| Bundle | 3 KB | 146 KB |
| Memory (PSS), idle / 1,000 rows | 86 / 90 MB (GTK backend) | 89 / 100 MB |

- **What does not come along yet:** hot update reloads but loses React state (Fast Refresh needs per-module bundling, the refresh transform and a hook, none of which exist); React children inside Native Shell's components, and so navigation and windows; error boundaries across the two systems. Animation classes pass through.
- **The hard part is Native Shell's reactive ownership,** not the reconciler: effects belong to whichever owner is current, and apps cannot reach `createRoot` or `runWithOwner`. Two bugs in the proof came from this (a leak of about 700 nodes per mount and unmount of 1,000 rows on one route; a list that stopped updating).
- **Dependence on internals:** `nsh:rt` is not meant for apps, but Native Shell's compatibility rule freezes every function a compiler ever emitted, since shipped bundles call them. The bridges ride on less protected behaviour.
- **From our React-on-Rune layer,** the reconciler's structure and the hooks carry over. The patch protocol, the Rust host, the Tailwind transform and the controlled-input sequencing are not needed on Native Shell.
- **The agent's estimate** to a React layer for app developers on Native Shell: 4 to 7 weeks for one engineer.

**What it does not change.** React here still runs on the embedded engine, with no Node APIs (D44), and Native Shell still has no Linux backend without GTK (D54). It removes one objection to Native Shell (signals in place of React, D41) and shows that our React layer can sit on a second renderer, which bears on Q75.

### 10.27 A second renderer for our protocol, on shared libraries (2026-12-15)

On branch `spike/own-host`, in `desktop/own-host-spike/`. A sizing proof for Q75: what our own renderer would cost, should Rune become a problem (D58). A second host for the React layer's protocol was written on winit, Taffy, Parley, Vello (with its CPU renderer) and AccessKit, with the same Node-API surface, so the React demo of 10.22 runs on it with nothing changed on the JavaScript side. It was cut short after the owner chose Rune; about three hours of building went into it.

**How far it got.** 3,835 lines of Rust. The first milestone (boxes, text, layout, press and hover, light and dark) was completed and checked: the Basics screen is close to pixel-identical to the Rune host's, 30 clicks counted 30, and 200 characters typed fast lost none. The task list, the 10,000-row list, the text screen and the motion screen render, but were not exercised. Not run at all: the GPU path, the accessibility tree, an input method, scrolling, focus movement, animation.

**Design finding: write it on the primitive libraries, not on Masonry.** Masonry's widgets each lay out their own children, which breaks flex layout across widgets (one layout tree for the window is needed); its paint pass has no group opacity, filters or backdrop; it has no animation; and its window driver is GPU only. What it would save comes mostly from Parley and AccessKit anyway.

**Against the Rune host** (two interleaved rounds, Node, CPU painter; first round / second round):

| | Own host | Rune host |
| --- | --- | --- |
| Memory, one app at 800x600 | 102 / 103 MB | 141 / 142 MB |
| Each further app | 51 / 51 MB | 72 / 73 MB |
| CPU to React's first frame, minimum | 100 / 80 ms | 117 / 95 ms |
| One-row change in 1,000 rows | 10.6 / 5.9 ms | 10.7 / 4.4 ms |
| Task toggle | 8.3 / 4.2 ms | 2.8 / 1.5 ms |
| Click to new pixels, median | 22.6 / 11.5 ms | 3.9 / 2.9 ms |
| Idle | 0% CPU, 2 wake-ups a second | 0% CPU, 4 wake-ups a second |
| Native module | 18 MB | 40 MB |

The own host is lighter and starts no slower. It is slower on interaction because any change re-lays out and repaints the whole window; Rune has damage tracking and incremental layout, which is part of what the long tail buys.

**The agent's estimates** (estimates, not measurements): a renderer at Rune's level is about 6 to 9 engineer-months for Linux only, and 15 to 24 for Linux, macOS and Windows. The toolkit layer would grow from about 2,300 lines to 30,000 to 60,000. On our own OS only (one compositor, which we write; one graphics stack; one input-method protocol; one accessibility bus) the long tail is about 40% of the cross-platform one.

**What Rune's carried patches are for,** from reading them: about 10,500 added lines against winit (about 6,300 for macOS and Windows windows, keyboard and input methods; 2,200 for Wayland; 1,160 for X11); about 7,700 against the GPU hardware layer (mostly Direct3D 12 and Vulkan memory, swapchains and device loss); about 5,000 against the text shaper (speed); about 14,000 against AccessKit's platform adapters. Most of it serves macOS and Windows.

**What would make leaving Rune hard,** and so must stay out of our interface (now rules in [13-app-framework.md](13-app-framework.md)): props defined by Rune's types and not by what they mean; behaviour tested only by looking at Rune; agent and test tools tied to Rune's inspect socket (we need our own small inspect protocol); our platform protocols living in Rune's patched winit or AccessKit; the macOS native text field leaking into the protocol; apps that only perform at Rune's speed.

### 10.28 macOS with a visible window: VoiceOver, real input, measured scrolling (2026-12-15)

On branch `spike/macos-vm-tests`, in `desktop/macos-vm-tests/`. The tests that 10.23 and 10.25 could not run on the owner's Mac, run in a macOS 27 virtual machine the owner offered: windows shown, keyboard, mouse and scroll events sent through the system, the accessibility tree read from another process, VoiceOver switched on and its spoken text read from its caption panel. Five apps were compared: Rune's drawn controls, Rune with hosted AppKit controls, our React demo on Rune, Native Shell, and a plain AppKit window. Nothing in Rune or Native Shell was changed. The VM's graphics device is paravirtual, so frame rates compare the frameworks with each other only.

**Text (D53): Native Shell is clearly ahead; Rune's own text field has defects on macOS.**

- Native Shell's fields behaved like AppKit's in every editing key, undo included; they have the full system right-click menu (Look Up, Translate, Spelling, Services), Japanese input and secure input.
- Rune's drawn field, which the React layer uses: Japanese input commits nothing; Return inserts no line break in the multi-line field; Command-Right and Option-Left are wrong when text is selected; press-and-hold types repeated letters before the accent; the right-click menu has only Cut, Copy and Paste. Pinyin works, with the candidate window under the caret.
- An AppKit field hosted in Rune is correct except that Command-Z does nothing, and Japanese input came out garbled.
- **Correction to 10.23:** hosted fields rotate with a transform, and popovers and blur draw over them. The earlier in-process finding (rotation ignored, a cut-out under popovers) did not reproduce with a visible window.

**Accessibility (D56): mixed, with gaps on both sides.**

| | Rune / React on Rune | Native Shell |
| --- | --- | --- |
| Tree for an outside client | Complete on the first query, about 0.3 s after launch | Real roles, visual order |
| VoiceOver reading | Tabs with position ("Tasks, tab, 2 of 8"); buttons and switches correct; slider read as "circular slider" | Reads like a native app |
| Value-change notifications to an outside observer | Delivered | None delivered |
| Setting a value from outside | Slider: accepted but ignored | Slider: not settable; a field's new text does not reach the app's state |
| Large virtual list | Rune's own list traps VoiceOver on the first row; the React layer's list let VoiceOver reach unmounted rows | VoiceOver stops at row 76 of 10,000 |
| Hosted AppKit controls in Rune | Read as "(none)" | not applicable |
| Other | Tab does not move focus when Full Keyboard Access is off; in the React demo, VoiceOver's activate did not toggle a checkbox | Tab moves focus even with Full Keyboard Access off |

**Scrolling, measured** (the same synthetic trackpad gestures, three runs each):

| Gesture | AppKit | Native Shell | Rune as shipped | Rune with its bounce on |
| --- | --- | --- | --- | --- |
| Drag past the top: overshoot / settle | 17 pt / 0.26 s | 12 pt / 0.30 s | hard stop | 92 pt / 0.61 s |
| Flick into the top: overshoot / settle | 94 pt / 0.67 s | 95 pt / 0.68 s | dead stop | 238 pt / 2.37 s |
| Flick mid-list: coast distance / time | 643 pt / 0.73 s | 686 pt / 0.77 s | 1,049 pt / 1.39 s | 1,069 pt / 1.39 s |

Native Shell matches AppKit closely. Rune coasts about 1.6 times as far, either stops dead at an end or, with its bounce on, overshoots 2.5 times as far and takes 3.5 times as long to settle. A wheel notch moves 10 pt at once in AppKit and Native Shell, and 40 pt animated over 0.4 s in Rune.

**Frame rates and CPU** (paravirtual graphics): both hold about 60 frames a second for animation with blur. Rune uses 5 to 9% CPU in the app; Native Shell 2 to 3% in the app and 8 to 12% in the window server. Idle: Rune 0%, Native Shell 1.0 to 1.4%. Native Shell scrolls its list at 46 to 58 frames a second. 200 fields on one screen during a flick: 250 ms of CPU for hosted fields in Rune, 160 ms for Native Shell, 140 ms for Rune's drawn fields.

**Hot reload on macOS:** the React layer's works. Native Shell's development server rebuilt each edit in 7 to 16 ms but the running window never showed the change; a follow-up check was not run.

**Not checked:** dictation (no voice input), Writing Tools (appeared nowhere, the reference included), Pinyin in AppKit-based fields (an automation limit), a real trackpad, real GPUs, editing keys in a hosted `NSTextView`.

**What it means for D58.** Rune is the renderer we build on, and on macOS it does not yet meet D53 with its own text field and has specific accessibility defects. Each is a defined piece of work: either fixed in Rune (a request to its owner or a patch we carry) or avoided by hosting AppKit text fields, which the backend can do without the protocol knowing. The list is in [13-app-framework.md](13-app-framework.md), section 10. Native Shell remains the stronger macOS renderer today, which keeps Q72 open.

### 10.29 Tiwi-style styling in TypeScript and Rust (2026-12-15)

On branch `spike/tiwi`, in `desktop/tiwi-spike/`. A proof of D57: styled components with Tailwind classes and typed variants, in both languages, with editor support checked by script.

**TypeScript: it holds.**

- Tiwi's own code is reused. The one change it needs is that its class merge becomes a parameter and a new entry point exports its builder (about 120 lines of difference, kept as a patch; Tiwi's own 54 tests still pass on the patched copy). The build step replaces each class string with a token and registers the compiled style; at run time the layer's 1 KiB property merge gives "later declaration wins". 34 of Tiwi's tests, ported, pass through the build step.
- Two demo screens rewritten in the styled form match the inline-class originals exactly: 0 pixels different and identical element trees in seven states, dark included.
- Hot reload of a template or a variant: 9 to 23 ms from save to frame, state kept in all 12 runs.
- Variant props are typed: `$size="huge"` is a TypeScript error naming the allowed values.
- The Tailwind language server, with Tiwi's documented settings, completes and hovers in the base template, in boolean and grouped variants and in extensions, and lists our own additions. It does not flag classes our renderer cannot draw, so the proof wrote a small language server of ours (about 100 lines) that reports unknown and unsupported classes at the exact class as the developer types. An editor extension to start it was not written.

**Rust: it holds, and passes D52's bar with one caveat.**

- A macro declares a component with ordinary string literals for its classes and its variants. It produces a plain copyable style value in our own terms, built by field assignments, with no parsing or allocation at run time. Each variant group becomes an enum and each variant a method; extension works across modules. Only a 210-line adapter names Rune.
- The Rust language server's completion, hover, go-to-definition and type errors all work on the generated items and on expressions passed to them. An unknown class is an error while typing, but it marks the whole string literal, with the class and its position in the message; marking the exact class needs a compiler feature that is not yet stable.
- The Tailwind language server completes and hovers inside the macro's class strings in Rust files. Without that extension a developer has checking but no completion inside the strings.
- Tailwind's engine is JavaScript, so the Rust side has its own resolver reading the same theme file. On the demo's classes plus edge cases the two resolvers agree on 238 of 238. Across the 38,993 classes Tailwind lists, 164 work only in TypeScript (gaps in the Rust resolver), 24 differ, and 3,754 are a warning in TypeScript and an error in Rust.
- Rendering matches the hand-written original apart from one-step colour rounding and one real difference: Tailwind's `truncate` clips its overflow, where Rune's own truncation does not.
- Not measured: Rune's hot reload for an edit inside a class string.

**Found on the way.** Tailwind combines some classes through shared variables (a shadow and its colour, a ring and its colour, gradient stops), so a variant such as `shadow-red-200` compiled alone would set nothing; both sides now resolve each variant together with the component's base classes. A class that only resets a value, such as `h-auto`, cannot undo a base value by property merging and needs an explicit "unset".

**Decided from it** (D65): Tiwi itself with the patch in TypeScript, to go upstream once the shape is settled; the Rust macro is named `tiwi`.

### 10.30 Two follow-ups on macOS (2026-12-15)

Added to branch `spike/macos-vm-tests` when the test VM's screen was unlocked again. Native Shell's development server never updates the running window on macOS: it reports each rebuild, but the window keeps the old code, even after the edited screen is remounted (the cause was not looked for, and may lie in how the proof starts its demo). A multi-line AppKit text view hosted in Rune edits correctly in every key tested, except that undo does nothing; the hosted single-line field has the same fault.

### 10.31 A web engine shared by every app, measured (2026-12-15; Q83)

The owner asked whether Chromium, loaded once by the OS instead of once per app as in Electron, would make HTML and React apps fast and light enough to be the app runtime. The same demo was built as a web app and run in one shared Chromium, in a minimal shared host, in WebKitGTK and in Electron, against our own figures. Write-up, method and raw data: `desktop/web-runtime-eval/`. Everything was measured without a GPU (800x600, software compositing, aarch64), so it says nothing about frame rates on real hardware.

| | Ours on Node | Rust on Rune | Electron, one per app | Shared Chromium | Minimal shared host |
| --- | --- | --- | --- | --- | --- |
| Engine with no app (MB) | none | none | none | 263 to 286 | 193 |
| First app (MB) | 80 to 95 | 40 to 52 | 330 to 389 | 463 to 477 | 343 to 353 |
| Each further app, 1,000 rows on screen (MB) | 21 to 25 | 9 to 14 | 154 to 199 | 71 to 84 | 75 to 83 |
| Each further app, a small screen (MB) | same | same | 118 to 120 | 24 to 25 | 27 to 28 |
| Ten apps (MB) | about 300 (arithmetic) | about 150 (arithmetic) | 1,749 to 2,140 | 1,087 to 1,227 | 1,004 to 1,110 |
| New app with the engine running (ms) | 53 to 73 | 25 | 422 (cold engine) | 153 to 308 | window in 13 to 21, paint in 58 to 139 |
| Click to frame, median (ms) | 3.4 | not measured | 12 to 14 | 9 to 12 | 10 to 11 |

What it shows:

- **Sharing the engine works as hoped for small apps:** a further small app costs about what ours costs on Node, and a window opens in tens of milliseconds when a host of our own is asked directly (Chromium's own launcher takes 150 to 300 ms because it starts a second browser to pass the request on).
- **Each app keeps its own renderer process, and that is the floor.** No setting removed it; the only mode that shares renderers puts same-origin apps on one thread. Per-app memory then grows with the page: three to eight times ours with 1,000 rows on screen.
- **The engine's fixed cost, 190 to 290 MB, is paid at login** whether or not a web app is open.
- **Code outside the interface is extra:** a Node process per app adds about 27 MB each; one shared service is cheap but holds every app's system access in one process.
- **Precedents agree:** every system that lasted (LG's webOS, Android's WebView, WebView2, ChromeOS web apps) shares the engine's code and gives each app its own renderer. The one that put every app in one engine instance (Palm's webOS) ran out of memory.
- **Shipping the engine is large, permanent work:** a from-source build of 8.5 to 10 hours on a standard hosted runner (over the six-hour job limit), a new major release every two weeks with weekly security fixes, 360 to 460 MB installed. Bit-for-bit builds are achieved by two distributions.

Not measured: anything on a GPU, presented frames, memory pressure, a host of our own built on Chromium directly (an Electron-based minimal host stood in).

**Where this leaves Q83:** it does not change D58 unless the owner says so. Since D69 puts Chromium in the image for the browser anyway, the engine's fixed cost is already accepted there; web apps run in that shared engine become a possible second kind of app at little extra cost. Whether to offer that is the owner's.

## 11. Native dependencies

The base is built from source on freedesktop-sdk (D18), so the desktop can link only against what that SDK ships or what the base adds as its own element. This list is what the proofs have needed so far. It is provisional until the UI framework is chosen (Q4). The base-system owner checks it against the SDK's element list.

**Needed by the compositor (confirmed by the spike)**

- Wayland (libwayland, wayland-protocols) and libxkbcommon with xkeyboard-config
- Mesa: EGL, OpenGL ES, GBM, and libdrm; llvmpipe for the software OpenGL path
- pixman
- libseat (seatd or logind), libinput and libudev, for the real-hardware backend that is not yet written
- D-Bus (dbus-daemon or dbus-broker): one session bus per agent desktop
- Podman, for agent desktops in rootless containers

**Needed by every UI framework candidate**

- fontconfig and FreeType
- Vulkan loader and Mesa Vulkan drivers, with lavapipe as the software fallback
- Fonts covering Latin, Arabic, Hebrew, CJK, Devanagari, Thai and colour emoji (Noto was used; the emoji font is Noto 3D, D253)
- AT-SPI (at-spi2-core) for screen readers and for bridging third-party apps
- An input-method framework; the proofs used fcitx5 with its Chinese add-ons
- SQLite, unless the framework bundles its own

**Depends on choices not yet made**

- A JavaScript runtime (Node.js, Bun or a lighter one) if TypeScript apps are supported (D43 to D47)
- OpenSSL, ALSA, libxcb and libX11 development files: needed to build GPUI only
- GTK 4 and a screen reader (Orca) for third-party app integration and accessibility testing
- PipeWire and xdg-desktop-portal: expected for screen capture and portals, not yet used by any proof

**Build rules that follow from D18**

- Keep `Cargo.lock` committed; release builds run offline with every crate pinned by hash.
- No build script may download anything. Git dependencies are allowed only when pinned to a commit.
- Do not rely on Fedora-specific paths or packages, or on SELinux.
- Do not patch SDK components; a patched library becomes one of our own elements.

**Checked against freedesktop-sdk 26.08.6 (2026-12-10).** The base-system owner checked this list by element name; versions and build options were not checked. The full table is section 11 of [07-from-source-base.md](07-from-source-base.md). Almost everything is present, including libseat, libinput, Podman and the Noto fonts. Missing, so each becomes one of our own elements if needed:

- An input-method framework: only client libraries are present, not fcitx5 or the IBus daemon.
- A JavaScript runtime: neither Node.js nor Bun.
- Orca and any speech synthesizer (to be added as elements of ours, D478).
- GTK 4, libadwaita and Qt on the host, and a fallback portal backend. Third-party apps bring their own toolkits in their Flatpak runtimes.

One gap in what is present: the SDK's aarch64 Mesa has no virtio (Venus) Vulkan driver, so Rouge in an aarch64 VM would fall back to software Vulkan unless the base adds it.

## 12. Requirements from the state, app and agent decisions

Decisions D21 to D31 (2026-12-10) add work for the compositor and shell that the original analysis did not cover. The details of the state model are in [04-state-model.md](04-state-model.md). Nothing here is designed yet.

**Sign-in screen and user switching (D22, D28)**

- The system is multi-user. The OS is verified but not encrypted; each user's folder is encrypted and unlocked by that user's password at our own sign-in screen, the only prompt after power-on.
- The sign-in screen is ours: a compositor session that runs before any user's folder is unlocked. The proposed route is that it talks to systemd-homed directly.
- It can read only the machine's shared store (D30), so its own settings, such as display layout, keyboard layout and language, must come from there or from defaults.
- Fast user switching: more than one user session alive at once, with the display handed between them, and a lock screen per session. It is in the first version (D252).
- Accessibility must work at the sign-in screen before anyone has signed in: a screen-reader shortcut, large text and high contrast. Orca and a speech synthesizer are not in the base SDK (section 11).
  - The first release has a screen reader: Orca with the voice eSpeak NG, as a part of the system (D478, the owner, 2026-12-29; T2423). Command+F5 turns it on, and Command+Option+S too.
  - Without a voice in version 1, as a known gap: the question for a recovery key at start-up, the text sign-in for emergencies, and the installer's "cannot start" screen (D478, T2650).
  - Only that service of ours gets keys and other apps' controls. The setup, sign-in and locked screens speak for themselves, with no reader running there, and it is stopped while the screen is locked.

**Added by D106 and D111 to D114 (2026-12-11)**

- Before sign-in, the sign-in screen may read each user's account card: name, picture, language, keyboard layout and accessibility needs (D111). It can therefore show each user in their own language and switch on their accessibility settings before they type a password.
- Before anyone signs in, only time sync and OS updates run (D113). Nothing of a user's runs, agents included, so the sign-in screen cannot depend on any user service.
- The sign-in screen has no reset action. Each user can wipe their own account from inside it; only an administrator can factory-reset the machine (D112).
- Accounts build on systemd-homed behind our own front end, if it passes a stress test (D114). The sign-in screen talks to that front end, not to systemd-homed directly.
- Secure Boot is encouraged but not required (D106). Setup and Settings must say clearly when it is off.

**Folder layout (D25)**

- A user's Home holds exactly `files`, `apps`, `config` and `trash` (D577). Nothing adds, renames or removes anything in Home itself.
- The file manager presents `files` as Files, and Home, one level up, is in the Go menu.
- The session's XDG locations live under `~/config/xdg/`. The shell and first-party apps keep their own state under `config` or `apps`, never elsewhere.

**Apps and agents (D21, D23, D24, D26)**

- Apps are Flatpaks with read-write access to `~/files`, and no access to other apps or to settings.
- Agents get `~/files` only, not `config` or `apps`, unless granted. The agent manager's interface must make those grants visible and revocable.

**Settings (D30, D31)**

- Settings must show which values belong to the machine and which to the user. A Wi-Fi network or Bluetooth device is private to the user unless they deliberately share it with the machine.

### 10.13 The compositor's first stage (`desktop/compositor/`, task T236, 2026-12-19)

The first stage of the real compositor, not a proof: on `main`, checked by the workflow `desktop`. Its README holds how it is built, run and checked.

**Shown to work**, on the dev image made from the base system's run of 2026-12-18, in a VM, started by `rouge-session start` through a drop-in for the session's compositor unit (spec 34):

- About 3,100 lines of ours on Smithay at the base system's pin; a 5.8 MB binary that runs on the image with nothing copied beside it.
- One output through DRM/KMS, the seat from logind through libseat, input from libinput. The canvas, started as a transient unit of the signed-in user with nothing set by hand, is drawn as a window; clicking, typing, wheel scrolling, moving the window and a popup menu work.
- The session contract: `WAYLAND_DISPLAY` in the user's manager, then `READY=1`; a stop leaves the unit inactive with status 0 and no socket behind; after a kill the unit starts it again in 1.3 s under the same socket name; it leaves when logind removes its session.
- Idle: no frame drawn and no CPU used.
- Software rendering, which it chooses by itself from the device (1280x800, the canvas drawing on the CPU):

| | pixman | OpenGL ES on llvmpipe |
| --- | --- | --- |
| Start to ready | 199 ms | 583 ms |
| Memory with the canvas | 51 MB | 160 MB |
| Scrolling the canvas | 2.4% of a core, 31.5 fps | 12.9% of a core, 32.8 fps |

pixman is its default on a software device, because this stage only copies buffers; to be measured again when it draws effects (section 10.1 found pixman unable to draw rounded corners and shadows without a change to Smithay's renderer).

**Not shown:** a real GPU (so buffer sharing by dmabuf is untested), resizing a window, layer-shell clients, more than one output, hot-plug, the pixel-identical first frame of spec 35 (the device is opened without a reset and nothing is drawn before the first full frame, which is a plain color today).

**Limits written down for later stages:** every client gets every protocol it offers, layer-shell included (to be restricted to the shell's own processes); nothing privileged is offered (no screen capture, no virtual input, no session lock); its control socket for checks exists only when a flag asks for it, and is not the product's way to read the screen; clients do not survive a compositor restart, and restarting them is the shell's work.

**Outside review (task T239, 2026-12-19).** Two other models read the first stage, one for correctness and one for security: 38 findings, 37 real or partly real, all fixed on `main` or written down as limits. The worst: a popup grab was given to any client with any serial, which handed it the keyboard and the clipboard (the library does not check this at our pin; the compositor now requires the client to hold the input at that moment, a serial of an input event it was sent, and a mapped window); layer-shell was offered to every client (now only under a development flag); four panics a client could cause; frames that never came back after a failed render or a lost page flip. The headless check went from 17 failing steps to 93 passing, in a build with overflow checks on. Left open on purpose: a new window takes the focus when it maps (activation tokens are a later stage), and the number of objects a client may create is not bounded.

**The shell's processes (the coordinator's design, 2026-12-19; tasks T241 and T242).** The desktop's own pieces (background, menu bar, dock, overlays, notifications, the launcher) are apps built on our framework that draw layer-shell surfaces, each in a process separate from the compositor, so that a fault in one of them cannot take the compositor or the windows down. They are told apart from ordinary apps by how they connect, not by what they claim to be: the compositor starts each shell process itself, on a connection it creates and hands over as a descriptor, and offers layer-shell, and any later privileged protocol, on those connections only. No path exists that another process could open, and no process number, executable or name is checked. The compositor starts a shell process again when it dies, a few times a minute at most. This is a design of the desktop's coordinator, not a decision of the owner's; it follows the owner's principle that no single app can crash or take over the desktop (`specs/15-desktop-guarantees.md`).

**Decided (2026-12-21, D207 and D210): notifications, and the menu bar's status items.** A notification's banner appears at the top end of the screen, under the status items. Notifications are kept in a column at the screen's end, on the menu bar's own black, opened from the clock: the rounded area of the desktop is cropped from its end edge to make room, and nothing in it moves. The column is 392 pt wide, and each notice has a box of its own in it, laid out as its banner is. A notice's close control and its actions show in its corners, only under the pointer or with the keyboard's focus in it, as buttons, never behind a menu; Escape, or a press anywhere on the desktop, closes the column, and that press reaches no app. The status items open their own menus, as on the classic Mac, and a Control Center at the top of that column, opened by the clock and with no icon of its own (refined 2026-12-26), gathers tiles for Bluetooth, brightness, night light, Do Not Disturb and accessibility, with larger controls for the network, the sound and the battery. The column, its notices and the banners appear and leave on the standard motion, with a blur. The design: `kit/design/notifications.md` (section 15) and `kit/design/status-items.md`; the records: [D207](../decisions/D207-notifications-top-end-and-a-column-on-black.md), [D210](../decisions/D210-status-items-classic-plus-a-control-center.md).

**Decided (2026-12-27, D256): how long a notification stays.** One that nobody clears goes by itself after a week. An app takes its own back when they no longer matter. One that was cleared can be found for a little longer, unless its app has taken it back; where and how long is not designed yet (T2072). The record: [D256](../decisions/D256-notifications-stay-a-week.md).

**Decided (2026-12-27, D257): Command or Control.** The key for shortcuts is Command, as on a Mac, or Control, as on Windows: one choice of the person's for the whole desktop. Who chooses Command on a PC's keyboard uses the Windows key for it. The choice is built for our own apps (T1796). The record: [D257](../decisions/D257-command-or-control-for-shortcuts.md).

**Decided (2026-12-28, D263): typing Chinese and Korean.** fcitx5 does it, a program of others that runs beside our compositor, if everything it shows can be drawn in our look. Simplified and Traditional Chinese can both be typed. Control-Space switches between typing methods, as does the key made for it on a Korean keyboard, and the menu bar shows the current one while there is more than one. The Chinese word list is the one that comes with fcitx5. It is being built (T1922). The record: [D263](../decisions/D263-chinese-and-korean-are-typed-with-fcitx5-in-our-look.md).

**Decided (2026-12-28, D264): switching between apps and windows.** Command-Tab goes between the open apps, shown as a row of large icons with the name of the chosen one. Command with the key above Tab goes between the windows of the app in front. With Control as the key for shortcuts, Alt takes the place of Command, and both do the same. Nothing is built (T2208). The record: [D264](../decisions/D264-a-row-of-icons-switches-between-apps.md).

**Decided (2026-12-28, D265): the desktop of somebody who is behind.** Its sound stops when somebody else comes to the front: music pauses, other sounds are silent. An administrator can sign that person out, with their own password. Nothing is built (T1939). The record: [D265](../decisions/D265-the-sound-of-a-desktop-behind-stops.md).

**Decided (2026-12-28, D266): the menu at the bar's start, and how a session ends.** The mark at the far left opens the commands for the computer: About This Computer and Settings; Sleep, Restart and Shut Down; Lock Screen and Sign Out. Control-Escape opens it from anywhere. It asks only when something is unfinished, and before a session ends every window is closed as if by its close button, so that an app can ask about unsaved work. It is being built (T2200). The record: [D266](../decisions/D266-one-menu-holds-restart-and-the-windows-close-first.md).

**Decided (2026-12-28, D267): a menu that turns something on or off starts with a switch.** The Wi-Fi menu begins with its name and a switch, and stays open when the switch is turned. Bluetooth's menu is made the same way. The record: [D267](../decisions/D267-a-menu-that-turns-something-off-starts-with-a-switch.md).

**Decided (2026-12-28, D268): Bluetooth's menu.** It has a switch first and the paired devices below, where a press connects or disconnects. No row adds a device: pairing is only in Settings. Before the only keyboard stops working, the menu asks. The record: [D268](../decisions/D268-bluetooths-menu-connects-what-is-paired.md).

**Decided (2026-12-28, D270): the look of the dock.** Icons of 48 points with 12 between them and on every side; it can hide by itself; the name over an icon is always the app's; a pinned folder opens as a card as wide as its files, two to four, or as a standard menu. A prototype, not built (T780). The record: [D270](../decisions/D270-the-docks-look.md). A maximized window ends on the dock's drawn edge, one point over it, where a dragged window lines up too, and not over the room of its shadow (the owner, 2026-12-30, T2892).

**The dock by keyboard (T2613).** Control-F3 brings the keyboard to the dock; on a keyboard whose F3 sends its picture's key without Fn, Control with that key. Left and Right go along it, Home and End to its ends, a letter to the next item of that name; Return and Space open, Up and the menu key open the item's menu. Escape, the key again or a press elsewhere gives the keyboard back. No window is ever sent the key, and an app's declared menus cannot take it. It does nothing where the dock cannot be seen (over a fullscreen window), behind the lock and under a question for an administrator.

**Decided (2026-12-28, D271): the desktop's corners.** The area under the menu bar has rounded corners, 18 points with continuous curvature, on by default. Full screen is to have them too; until that is built (T1639) a window that fills the screen is whole. The lock's cover and the sign-in screen are drawn whole. The record: [D271](../decisions/D271-the-desktops-corners-are-rounded.md).

**Decided (2026-12-28, D272): the offer to open the apps again.** When the apps did not come back by themselves (D242), a notification like any other offers them, with Open and Not Now. The record: [D272](../decisions/D272-the-offer-to-open-apps-again-is-a-notification.md).

**Decided (2026-12-28, D276): how apps' menus reach the desktop.** By DBusMenu, for our apps and others; no protocol of our own. No app reads or presses another's menu, and a menu changes while its window is open. Designed, not built (T741). The record: [D276](../decisions/D276-apps-menus-go-one-common-way.md).

**Decided (2026-12-30, D489): every app shows its menus with no question.** In the bar and in the launcher, from its first start, while it is in front. The record: [D489](../decisions/D489-every-app-shows-its-menus-without-asking.md).

**Decided (2026-12-28, D277): Command in other makers' apps.** A new computer starts by its keyboard and the setup asks nothing. With Command chosen, the desktop hands other apps the Control form, unless the app's package says that it follows the choice. Our Terminal always copies and pastes with Control-C (with a selection) and Control-V. No list of exceptions for now. The record: [D277](../decisions/D277-command-works-in-other-makers-apps.md).

**How the compositor learns its shell pieces (the coordinator's design, 2026-12-19; task T253).** The first run of the background on our image started it with an argument written into the unit by hand (T242). Three ways were weighed: arguments in the unit (it works today, but changing the desktop's pieces means editing a unit); a folder of small declarations that the compositor reads; and the compositor reading each app's own declaration (which would tie the compositor to the framework's package format and make it look for installed apps). The design is the folder: one small file a piece (a name, the command, an order), installed under the image's `/usr/share` by the element that installs the piece and made at build time from the app's own declaration, so that a piece is still defined in one place; the machine's administrator can add, replace or remove a piece in `/etc` without touching the unit; nothing under the user's control is read, because an installed app may be granted the user's folder, and a declaration there would turn that app into a program with the shell's rights at the next sign-in (a user replacing a piece of the desktop is a later feature, through a setting the system mediates); a folder or file that is not root's, or that others can write, is skipped; a file that cannot be read is logged and skipped; `--shell` stays for tests. Like the paragraph above, this is a design of the desktop's coordinator, not a decision of the owner's.

**Who draws a window's frame (the coordinator's design, 2026-12-19; task T120, the design in `desktop/compositor/docs/window-frames.md`).** The compositor does not draw with the framework's renderer, and our look exists only there. Four ways were weighed: the compositor drawing frames with code of its own (an approximation of our look, with a second text stack); a shell process drawing each window's frame live as surfaces (exact, but the bar lags the content at every step of a resize); the framework's renderer linked into the compositor (exact, but a fault in it takes the whole desktop down, against `specs/15-desktop-guarantees.md`); and a shell process, the painter, that renders a frame's parts off screen with our renderer (the bar, the buttons in each state, each window's title, the shadow, the corner mask) while the compositor places, stretches and hit-tests them and moves, resizes and closes windows itself. The design is the last: every pixel is our renderer's, a resize waits on no other process, and a painter that dies changes nothing on screen. What the person sees and does (the keys that move any window, what minimize does before there is a dock, when an app is shown as not answering) is the owner's to choose, asked on T120.

