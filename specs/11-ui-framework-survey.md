# 11. UI framework survey: what the earlier search missed

Status: **Desk research, 2026-12-14. Nothing here was built, run or measured by us, and nothing here is decided.** The owner asked whether, with the goals widened by D49 to D51, we are missing UI frameworks. This spec answers that question for Q4 and Q72 in [open-questions.md](open-questions.md). It does not re-evaluate the eight candidates already covered in [02-desktop-environment.md](02-desktop-environment.md) section 10: Xilem on Masonry, GPUI with gpui-component, Dioxus Native on Blitz, React on Blitz, GTK 4 with Relm4, React on GTK 4 (GTKX), Native Shell and Day. It mentions them only where something changed materially.

Each claim carries one of four marks:

- **(repo)**: read in the project's own repository, README, documentation or release notes. This is the project describing itself, so a feature listed there is claimed, not shown working.
- **(metadata)**: dates, stars, licence and contributor counts read from the GitHub API on 2026-12-14.
- **(search summary)**: seen only in a search result or a secondary article, not in a primary source.
- **(inferred)**: our own reasoning from the facts above.

"Not verified" means we looked and could not confirm.

## Terms used

- **Self-drawing**: the framework draws every control itself (Flutter, GPUI, Rune). The look is the framework's, or ours, on every OS.
- **Native controls**: the framework maps each element to the host's own widget (AppKit on macOS, WinUI or Win32 on Windows, GTK on Linux). The look is the host's.
- **Per-host renderer**: one UI description with a different renderer per platform, some drawing native controls and some self-drawing (Exact, Valdi).
- **Agent driver**: a built-in interface through which an agent can read an app's UI tree, take screenshots and send input.
- **AccessKit**: the Rust accessibility library. On Linux it publishes the tree over AT-SPI (see [02](02-desktop-environment.md), terms).
- **Vello, tiny-skia, Parley, Taffy, winit**: the Rust GPU renderer, CPU rasteriser, text layout, layout engine and windowing library that several candidates share.
- **Hermes**: Meta's JavaScript engine, made for React Native. It is not Node.js or Bun.

## What the owner asked for (summary of D40 to D51)

1. We are the platform vendor. Our style is defined once, at platform level, and every app follows it (D49).
2. We ship a framework to outside developers, ideally one codebase for our OS, macOS and Windows. Web and phones are not required (D50).
3. State of the art, with macOS as the comparison: rich animation, complete accessibility, agent control through easy visibility into apps (D51).
4. A developer experience close to React: reactive, UI in code with no separate UI language, UI as a function of data. Hot reload that keeps state matters a great deal (D41).
5. App code in TypeScript and Rust, ideally both. For TypeScript, an ordinary Node.js or Bun process is preferred; a lighter embedded runtime is acceptable (D43 to D47).
6. Native, with no webview or browser engine, and state-of-the-art start-up, memory and speed (D48).
7. GPU first, with a working CPU-only fallback, on Wayland, with layer-shell surfaces for our desktop (D40).
8. Full text, internationalisation and input methods (D42).
9. Battery: partial repaint and no work when idle.
10. Licence: our code is MIT; no GPL; MPL-2.0 and LGPL only by the owner's choice.
11. Something we can live with: funding, cadence, contribution policy (agent-written code included), offline builds from pinned sources.

## 1. Summary

The risk the owner named was real. Four projects that fit the widened goals were public on 2026-12-14 and appear nowhere in our specs. Three of them were first published in October or November 2026. Two come from companies whose main business is developer tools for app builders. Several of them treat agent control as a primary goal, as we do, which no project did a year ago.

**Recommended for a hands-on proof, in order:**

1. **Rune** (github.com/anomalyco/rune, Anomaly, MIT, first commit 2026-10-22). A self-drawing Rust framework with an Elm-like model: one state struct and a pure `view(&state) -> El` function. Its README covers our Linux list almost point by point: a GPU renderer with a CPU painter fallback, `wlr-layer-shell` surfaces, AccessKit to AT-SPI, `zwp_text_input_v3` input methods, spring animation, Wayland blur, no work at rest, and hot reload that keeps state, scroll positions and running springs. Every app can also run headless, so an agent can render a PNG, dump the element tree and drive input. **Main risks:** it is Rust only, since TypeScript reaches it only through a small embedded JavaScript VM and not through Node or Bun. It is two months old and pre-release. It carries its own forks of winit, wgpu-hal, naga and AccessKit. And its maintainers **do not accept pull requests**: their agents act on issues instead.
2. **Exact** (github.com/expo/exact, Expo, MIT, first commit 2026-11-02, about 6,200 stars). An "agent-native" framework with a per-host renderer: real AppKit controls on macOS, and a painted host on Linux and Windows built on the same parts as our own proofs (Vello on the GPU, tiny-skia on the CPU, Parley, AccessKit). Its agent driver is the most complete we found: ten operations, a deterministic clock and a one-command verification report. App logic can be TypeScript (on Hermes) or Rust, and the project welcomes pull requests written by agents. **Main risk:** the UI is written in **Contract, a separate declarative language**, which D41 rules out. Its Linux host is also only at "a window, painting, basic input". A proof would test whether the owner accepts Contract given everything else Exact offers. If not, it is a source of ideas, not a candidate.
3. **GPUIX** (github.com/remorses/gpuix, Apache-2.0, first commit 2026-01-29, about 3,100 stars). React or Solid in TypeScript, running in an ordinary Node.js or Bun process, and drawing through GPUI via a native addon. This is the only project we found that meets D44 exactly (an ordinary Node or Bun process) on a GPU-native renderer, and GPUI is already one of our candidates. **Main risks:** one main maintainer. Linux support is behind macOS: its test renderer is "not yet" on Linux. Hot reload on native remounts the tree and loses state. And it inherits GPUI's weak CPU fallback.
4. **FerroUI** (github.com/wieslawsoltes/FerroUI, MIT, first commit 2026-10-05, release 0.6.0 on 2026-12-01). In effect Avalonia rebuilt in Rust. UI is written either in Rust (builders, `rsx!`, fine-grained signals, React-like components with hooks) or in compiled XAML. It ships complete control themes for five design languages, so a platform style is a theme crate that every app picks up. It renders with Skia (GPU or software) and has an experimental Vello backend. **Main risks:** one author made about 10,700 commits in ten weeks, so it is almost certainly agent-written and has a bus factor of one. Wayland is opt-in, and AT-SPI is listed for X11 only. The first build downloads a prebuilt Skia, which offline builds must replace with a source build.

**Watch, not proof yet:** Valdi (Snap, TSX, version 1.0 on 2026-11-30, but Linux is experimental and CPU-only, and there is no Windows target) and React Native on Linux (react-native-linux and Basalt, both active but with 3 to 10 stars).

**What changed among the earlier candidates:** GPUI is now a standalone repository (zed-industries/gpui, Apache-2.0) with AccessKit and `aria_*` props. A software-renderer pull request was closed without being merged, so its CPU fallback is still a GPU API run on the CPU (llvmpipe or lavapipe) (section 4).

## 2. Comparison table

Activity dates are the first commit and the last push, from GitHub on 2026-12-14 (metadata). "Own style" means our style can be set once at platform level. "Unknown" means not found.

| Project | App language | Model | Renders on Linux | Own style at platform level | macOS / Windows | Look on other OSes | Animation | Linux accessibility | Hot reload | Licence | Maintainers and activity |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **Rune** | Rust (JS scripts via embedded VM) | Elm-like: one state, pure `view` fn, keyed retained tree | Own wgpu renderer; CPU painter fallback; Wayland, X11, layer-shell (repo) | Yes: tokens and themes in code; self-drawn (inferred) | Both listed; macOS uses own Metal backend (repo) | Its own; can add OS materials (glass, Mica) | Analytic springs, layout and exit transitions, reduced motion (repo) | AccessKit to AT-SPI (repo); not tested by us | Yes, keeps state, scroll and springs (subsecond) (repo) | MIT | Anomaly; 2026-10-22 to 2026-12-14; about 10,700 stars; **no PRs accepted** |
| **Exact** | UI in Contract; logic in TypeScript (Hermes) or Rust | Declarative Contract components; pure views, actions | Painted host: Vello GPU or tiny-skia CPU; winit, Wayland, X11, DRM/KMS; Parley; AccessKit (repo) | Possible on the painted host; platform owns look by design (inferred) | macOS: AppKit, works; Windows: early (repo) | Host's own controls on Apple; painted elsewhere | Transitions, springs, keyframes, gestures, layout and exit animation (repo) | AccessKit dependency present; Linux status not stated (repo) | Live replacement of Contract, TS and Rust (repo); state kept not verified | MIT | Expo; 2026-11-02 to 2026-12-14; about 6,200 stars; agent-written PRs welcome |
| **GPUIX** | TypeScript (React or Solid) in Node.js or Bun | React with a custom reconciler over GPUI | GPUI (wgpu on Linux) (repo) | Theme props on some components; no platform theme seen (repo) | macOS Metal, Windows DirectX (repo) | Its own | `motion.div`, `AnimatePresence` (repo) | Via GPUI's AccessKit (repo) | `bun --hot` remounts, **loses state** on native (repo) | Apache-2.0 | One main maintainer (447 of about 500 commits); 2026-01-29 to 2026-11-28; about 3,100 stars |
| **FerroUI** | Rust, or compiled XAML | Signals, `rsx!`, hooks with a reconciler; or XAML with bindings | Skia (Vulkan, GL or software), Vello experimental; X11 default, Wayland opt-in, framebuffer (repo) | Yes: full control themes (WinUI 3, Fluent, Material 3, macOS 26, Simple) (repo) | Both, CI-tested; screen readers not verified (repo) | Its own themes; can mimic each host | Transitions, keyframes, composition animations, Lottie (repo) | AT-SPI on X11; Wayland not stated (repo) | Experimental `rsx!` hot reload keeping state (repo) | MIT (some parts Apache-2.0) | One author; 2026-10-05 to 2026-12-14; 376 stars |
| Valdi (Snap) | TypeScript (TSX) | Class components with `onRender`, reactive | Experimental: SnapDrawing (Skia) in SDL3, **CPU only** in stage 1 (repo) | Unknown | macOS supported; **no Windows** (repo) | Host's native views on Apple and Android | Animation and gesture system (repo) | **None yet**; needs its own RFC (repo) | Yes, "milliseconds" (repo) | MIT | Snap; 1.0.0 on 2026-11-30; about 16,400 stars |
| Lynx (ByteDance) | TypeScript (ReactLynx) | React-like, two threads | **No Linux UI**; render-to-texture only (maintainer, 2025) | Unknown | Both since 3.7 (2026-04-16), own engine (repo blog) | Its own engine on desktop | CSS animations | n/a | Yes | Apache-2.0 | ByteDance; 4.3.0 on 2026-12-14 |
| react-native-linux | TypeScript (React Native) | React Native, New Architecture | Fabric to Skia on Vulkan, Wayland only; **no CPU path**; pre-alpha (repo) | Unknown | No (Linux only) | n/a | RN's | **Planned** (AccessKit) (repo) | Not mentioned | MIT | Small org; 2026-09-01 to 2026-11-17; 10 stars |
| Basalt | TypeScript (React Native) | React Native on RN's C++ core | GTK 4 widgets, Pango (repo) | No: host widgets | AppKit; Win32 with Direct2D (less finished) (repo) | Host's | RN's | AT-SPI via GTK (repo) | **No Fast Refresh** on RN 0.86 (repo) | MIT | One person; 2026-09-09 to 2026-12-12; 3 stars |
| React Native Windows / macOS | TypeScript | React Native | **No Linux** | No | Microsoft-maintained, Windows on New Architecture (search summary) | Host's | RN's | n/a | Fast Refresh | MIT | Microsoft; RNW 0.85 on 2026-10-20 |
| Expo Desktop | TypeScript | Expo on RN macOS and Windows | **No Linux** | No | Best-effort (search summary) | Host's | RN's | n/a | Yes | Unknown | Community talk, May 2026 (search summary) |
| Perry (+ perry-react) | TypeScript compiled to native code | SwiftUI-like `perry/ui`; React layer rebuilds whole tree | GTK 4 widgets (repo) | No: host widgets | AppKit, Win32 (repo) | Host's | Not documented | Via GTK (inferred) | Not documented | MIT | PerryTS; 2026-01-19 to 2026-12-14; about 5,300 stars; perry-react idle since 2026-04 |
| Hozo | TypeScript (RN vocabulary) | Compiler to HTML or React Native | **No desktop** (repo) | n/a | No | n/a | n/a | n/a | n/a | MIT | One person; 2026-08 to 2026-12; 5 stars |
| Hypen | Own UI language; logic in several languages | Streamed declarative UI | "Desktop" listed, unclear (repo) | Unknown | Unknown | Unknown | Unknown | Unknown | Yes (repo) | MIT | Small; 2026-04-26 to 2026-12-14; 62 stars |
| LoopUI | C++ | "Agent-first" | **No Linux** (repo description) | Unknown | Both | Its own | Unknown | n/a | Unknown | Apache-2.0 | One person; 2026-11-23 to 2026-12-14; 237 stars |
| Halcyon | Rust | Retained widget tree | wgpu; Linux "needs testing" (forum post) | Unknown | macOS, Windows tested | Its own | Unknown | Not mentioned | Unknown | MIT | 2026-11-23 to 2026-12-13; 19 stars |
| Kael, Glass-HQ/gpui | Rust | GPUI forks | As GPUI | As GPUI | As GPUI | Its own | As GPUI | As GPUI | No | Apache-2.0 / none stated | Small; Kael last push 2026-10-18, Glass-HQ 2026-05-16 |
| Fenestra | Rust | Own | winit, wgpu, Vello, Parley, Taffy (repo) | Unknown | Unknown | Its own | Unknown | AccessKit in windowed runner (search summary) | Unknown | Apache-2.0 | One person; last push 2026-09-19; 15 stars |
| WarpUI | Rust | Own (Warp terminal's toolkit) | GPU (not verified) | Unknown | Both (Warp ships there) | Its own | Unknown | Not verified | Unknown | MIT crates in an AGPL repo | Warp; client opened 2026-04 (search summary) |
| Deno desktop, `raw` backend | TypeScript (Deno) | None: a window, input and WebGPU only | You draw everything yourself (docs) | n/a | Both | n/a | n/a | None | n/a | MIT | Deno; since 2.9, unstable |
| Electrobun | TypeScript (Bun) | Webview, plus optional WGPU surfaces | System webview | No | Both | n/a | n/a | n/a | n/a | MIT | Active; webview-based, so out |
| SwiftCrossUI | Swift | SwiftUI-like | GTK 4 widgets (repo) | No: host widgets | AppKit, WinUI (repo) | Host's | Unknown | Via GTK | Yes on Linux since 0.7 (search summary) | MIT | moreSwift; 0.11.0 on 2026-11-19 |
| Skip | Swift | SwiftUI to Compose | **No Linux** | No | No (Apple and Android only) | Host's | SwiftUI's | n/a | Unknown | Apache-2.0 | Active; 1.9.26 on 2026-12-12 |
| Compose Multiplatform | Kotlin | Compose | Skia through AWT, so **XWayland**; native Wayland not ready (search summary) | Yes (own design system) | Both stable | Its own | Rich | Not verified | Stable since 1.10 (JetBrains blog, 2026-01) | Apache-2.0 | JetBrains; 1.13.0 on 2026-12-01 |
| Avalonia 12 | C# | XAML and MVVM, or C# markup | Skia; native Wayland since 12.1 (search summary) | Yes: control themes | Both stable | Its own | Rich | AT-SPI2 since 12.0 (search summary) | Third-party only (not verified) | MIT | AvaloniaUI; 12.2.1 on 2026-12-01 |
| Uno Platform | C# | XAML or C# markup (WinUI API) | Skia (not verified for Wayland) | Yes: themes | Both | Its own or Fluent | Rich | Not verified | Yes | Apache-2.0 | Uno; 6.7 on 2026-12-08 |
| Flutter | Dart | Widget tree, reactive | Skia or Impeller, GTK embedder | Yes | Both stable | Its own | Rich | Not verified | Yes, keeps state | BSD-3-Clause | Google, with Canonical on Linux |
| Qt Quick + Qt Bridges | QML for UI; Rust or other language for logic | Declarative QML | Qt RHI (GPU), software adaptation | Yes (styles; KDE Union) | Both stable | Its own or styled | Rich | AT-SPI | QML live reload (not verified) | LGPL-3 / GPL / commercial | Qt Group; Rust bridge technology preview 2026-10-27 (search summary) |
| React NodeGUI | TypeScript | React on Qt Widgets | Qt Widgets | Qt styles | Both | Qt's | Limited | Via Qt | Unknown | MIT (Qt is LGPL) | **Dormant**: last push 2023-11 |
| Makepad 2 | Rust plus the Splash script language | Own DSL | Own GPU renderer | Yes | Both | Its own | Yes | Not verified | Yes (repo summary) | MIT | Active; no tagged release |
| Freya 0.4 to 0.6 | Rust | Own reactive core, components and hooks | Skia | Yes | Both | Its own | `use_animation` | AccessKit (repo) | Not verified | MIT | One main maintainer; 0.6.0-alpha.5 on 2026-12-13 |
| iced 0.14 | Rust | Elm | wgpu or tiny-skia | Yes (themes) | Both | Its own | `Animation` API (0.14) | Not verified | Yes (0.14, 2025-12-07) | MIT | Active; no release in 2026 |
| Ribir | Rust | Own declarative | Own | Unknown | Both | Its own | Yes | Unknown | Unknown | MIT | Quiet since 2026-04-21 |
| A2UI, json-render | Any (agent-generated) | UI as data streamed by an agent | Renders with host component libraries | n/a | n/a | n/a | n/a | n/a | n/a | Apache-2.0 | Protocols, not toolkits |

## 3. Per-project notes

### 3.1 Rune (shortlisted)

**What it is.** "A native GPU-rendered Rust UI framework for macOS, Windows, Linux, iOS, Android and the web, with its own renderer, text, layout and springs" (repo). Built by Anomaly, the company behind the OpenCode coding agent, and used for a coding-agent desktop app (repo screenshots; the link to OpenCode Desktop is a search summary).

**Evidence (all repo unless marked).**

- Model: `fn view(s: &State, cx: &mut Cx<State>) -> El`. Handlers mutate `&mut S` between frames, then `view` runs again. `.key(..)` keeps identity for focus, scroll, text fields and spring tracks. `REACT.md` maps React concepts one by one: memo, context, refs, portals, aria props, Testing Library. Layout is Taffy flexbox and grid through builder methods that read like Tailwind.
- Rendering: one instanced quad pipeline for rounded rects, shadows, gradients, paths, images and glyphs. `backdrop_blur`, Wayland blur, macOS glass and Windows Mica. `CpuFirst`: the first frame paints on a CPU painter while the GPU starts, and the app stays on the CPU painter when only software adapters exist (lavapipe, WARP). Windows fall back to the CPU painter when no Vulkan driver exists.
- Linux: Wayland and X11, `wlr-layer-shell` overlays, StatusNotifierItem tray, dmabuf video, `zwp_text_input_v3` IME, AT-SPI through its AccessKit fork.
- Battery: "zero work at rest". Hover and press repaint without rerunning `view`. GPU targets and images are dropped after 10 s idle, with `malloc_trim`.
- Agents: every app runs headless. `--snap` writes PNGs, `--tree` dumps the element tree, `Runtime::accessibility_json` and `accessibility_action` drive it. There is a scripted capture mode with virtual time, and hot reload can write a fresh PNG and tree on every patch.
- Hot reload: through Dioxus's `subsecond`. Function-body edits patch in place and keep app state, scroll and springs; signature and type edits restart.
- Offline builds: a documented path "from a mirror or without network", with a script that checks every pin. Dependencies use git revisions of its own forks (winit, sctk-adwaita, parley, wgpu-hal, naga).
- People and activity (metadata): two humans hold most commits (4,343 and 2,040), plus a bot. No tagged releases; dev snapshots are staged for crates.io.

**Against the goals.** Strong on 1, 3, 6, 7, 8 and 9. Goal 4 is met in the Elm style the owner accepted, not as React with hooks. Goal 5 is half met: Rust only, with a pure-Rust embedded JavaScript VM ("PsychoScript") for script panels, not Node or Bun. Goal 2: same look everywhere, so Q72 would be answered "our look everywhere". Goal 11 is the weak point: it is two months old, carries forks of four ecosystem crates, has a single company behind it, and accepts no pull requests. We could not upstream a fix; we could only file an issue or fork.

**What a proof should test.** Build our standard demo. Measure start-up, memory and idle CPU on the same benchmark as [02](02-desktop-environment.md) section 10.7. Check Orca on a text field, fcitx5 with Chinese input, a layer-shell panel, the CPU painter under no GPU, and a hot-reload session that keeps state. Then try an offline, pinned build inside our BuildStream setup.

### 3.2 Exact (shortlisted, conditional)

**What it is.** "An agent-native, all-platform app framework from Expo" (repo). Expo co-founder Charlie Cheever is its top contributor (metadata). It is "not a cross-platform framework": each host is meant to look native on its own terms (repo).

**Evidence (repo unless marked).**

- UI in `.contract` files: `component`, `state`, `action`, `view` blocks, with CSS layout and property names. Views are pure; side effects happen only in actions. Logic lives in TypeScript (Hermes bytecode on native hosts), in Rust (native, with live replacement), or in HTTP or GraphQL sources declared in Contract with no JavaScript at all.
- Native hosts: a Rust VM runs a compiled plan, with layout on a patched Taffy. Apple hosts present real AppKit or UIKit controls. Linux and Windows draw through a shared painted host. Its Linux `Cargo.toml` uses winit, smithay-client-toolkit, softbuffer, tiny-skia, AccessKit with `accesskit_winit`, and zbus. The painted host uses Vello on wgpu and Parley. This is essentially the stack of our own Xilem and Blitz proofs.
- Linux status is "Works: a window, painting, basic input". Windows is "Early", with UI Automation through AccessKit and IME working.
- Agent driver: ten operations (`tree`, `screenshot`, `tap`, `type`, `state`, `layout`, `logs`, `clock`, `prefer`, `perf`) on every host. Time advances only when the driver moves the clock. `verify` builds the app, runs its tests and checks light and dark mode, widths, accessibility trees, dynamic-type overflow and scroll feel in one report. Development builds map every rendered node to its source line.
- Contribution: "Most of Exact is written by coding agents under the maintainers' direction". The contributing guide is a brief to hand to your own agent, and pull requests are reviewed by agents from more than one model family. Design documents ("LLP") are private.
- Bun 1.4.2 is pinned for tooling, and `setup` fetches "offline crate caches" and "attested Hermes bundles".

**Against the goals.** It fails goal 4 on its central design choice: a separate UI language. It meets goal 5 only through Hermes, not Node or Bun. On goal 1, the per-host design suits a platform vendor well. We would own a "host" (our painted host, our style) the way Apple owns AppKit (inferred). Goal 3 for agents is the best we saw. Goal 11 is good on funding and contributions, but it is pre-1.0, "changes daily" and has no packaged release.

**Why it is still on the list.** If the owner relaxes "no separate UI language" for a language that is small, typed, pure and agent-friendly, Exact becomes a strong candidate, and its Linux host is close to what we already built. If not, its driver and verify design are the main ideas to borrow (section 5). This is the owner's call.

### 3.3 GPUIX (shortlisted)

**What it is.** "Node.js & Bun bindings for Zed's GPUI. Build memory efficient native apps with React or Solid.js" (repo). A Node-API addon built with napi-rs holds a retained tree on the Rust side. React or Solid adapters send batched mutations, and GPUI lays out with Taffy and draws (repo site).

**Evidence (repo site).** It runs as an ordinary Bun or Node process. Accessibility goes through GPUI's AccessKit, with `role` and `aria-label` props mapped. It has `motion.div` and `AnimatePresence`, and test automation with a pausable clock and video recording. Linux support lags: "GPU test renderer: not yet on Linux", PNG capture waits on GPUI's headless wgpu renderer, and the native addon cannot be hot reloaded. Styling uses inline style objects, not Tailwind classes.

**Against the goals.** It is the only find that meets D44 literally (goal 5) on a GPU-native renderer (goal 6), and it does so on GPUI, one of our candidates. It is weak on goal 11 (one maintainer) and on hot reload (goal 4: state is lost on native). It also inherits GPUI's gaps: no CPU renderer of its own (goal 7) and no platform theme layer (goal 1). We already proved React on Blitz (section 10.5 of 02), so a proof only needs to answer two things: does React on GPUI keep GPUI's start-up and memory figures, and does it work on Wayland.

### 3.4 FerroUI (shortlisted)

**What it is.** A Rust framework with "a complete control library, a styled property system with data binding, control themes for five design languages and a GPU composition renderer" (repo). Its API follows Avalonia and WPF ("the .NET-named API"). Its author is known from the Avalonia ecosystem (not verified beyond the GitHub account).

**Evidence (repo).**

- UI in Rust uses generated builders, `rsx!`, SolidJS-style signals, and function components with `use_signal`, `use_effect` and `use_context` plus a reconciler. UI can also be written in XAML compiled to Rust; the two mix.
- Themes: WinUI 3, Fluent, Material 3 Expressive, macOS 26 and Simple, in light and dark, built on selectors, styles, control themes and transitions. This is the WPF "lookless control" model: logic and look are separate, so a platform theme crate restyles every control in every app (inferred).
- Rendering: a compositor thread with dirty-region tracking and composition animations. Skia runs through Vulkan, GL or software; Vello is experimental in CPU, hybrid and GPU modes. Text uses HarfBuzz.
- Linux: X11 is complete, with XIM, IBus, Fcitx, portals and AT-SPI. Wayland is opt-in, with text input and fractional scaling, but accessibility is not listed for it. It was tested under headless sway and Mutter, not on a GPU desktop.
- It "was verified in continuous integration, in virtual machines... not on a range of real devices".

**Against the goals.** Best fit for goal 1 of anything we found. Goals 4 and 5 are met for Rust only. Goals 7 and 8 are met on X11 and partly on Wayland. Goal 11 is poor: one author, two months old. Skia is a large C++ dependency that FerroUI downloads prebuilt by default; we would build it ourselves (inferred).

### 3.5 Notable rejects

- **Valdi** (Snap). TSX compiled for Snap's runtime, and stable at 1.0. But Linux is "development only": the accepted RFC 0001 adds an SDL3 window with CPU raster presentation first. Text editing, IME and accessibility each need a further RFC, and GPU rendering comes later. There is no Windows target, and Windows is not supported as a development host either (repo). Fails goals 2, 3 and 7 today. Watch it: the RFCs are well specified, and Snap promises a stable API.
- **React Native on Linux.** react-native-linux (Fabric to Skia on Vulkan, Wayland only, pre-alpha, accessibility planned) and Basalt (RN's C++ core on GTK 4, AppKit and Win32; one person; no Fast Refresh) are serious engineering, but each has one or two people and almost no users (metadata). Microsoft's React Native for Windows and macOS have no Linux. Expo Desktop is community glue for macOS and Windows only (search summary). Amazon's Vega OS reportedly runs React Native's Fabric on Linux, but its renderer is not public (search summary, not verified).
- **Lynx** (ByteDance). Desktop arrived in 3.7 (2026-04-16) for macOS and Windows with its own engine. Linux UI is "yet to be planned", and a June 2026 question about Linux got no answer.
- **Perry.** It compiles TypeScript to native code with its own runtime (about 95% Node compatibility, self-reported), and its SwiftUI-like UI maps to GTK 4 on Linux. Not an ordinary Node process, not React. Styling is per-widget function calls. Its React layer has seen no commits since April 2026.
- **Separate UI languages:** Hypen, Makepad 2 (Splash) and Qt Quick (QML, including the new Rust bridge) fail goal 4. Qt is also LGPL or GPL (goal 10).
- **Wrong language:** Avalonia, Uno and MAUI (C#), Flutter (Dart), Compose Multiplatform (Kotlin; still XWayland on Linux), SwiftCrossUI and Skip (Swift). All fail goal 5. Several are mature and are mined for ideas in section 5.
- **No Linux:** LoopUI, Hozo, Lynx, React Native for Windows and macOS, Skip.
- **Webview-based:** Electrobun and Tauri (no native renderer was announced; search summary). Deno desktop's `raw` backend has no webview, but it gives only a window and WebGPU, with no UI toolkit.
- **Too young or too small to judge:** Halcyon (announced 2026-11-28; Linux "needs further testing"), Fenestra, Kael and other GPUI forks, and Snow UI (not verified).
- **WarpUI.** Warp's Rust toolkit, MIT-licensed inside an AGPL repository since April 2026 (search summary; the `warpui` crates are visible in the repo). Not packaged as a framework for others. Accessibility not verified.

## 4. Second looks at earlier candidates and set-aside projects

- **GPUI: material change.** The `zed-industries/gpui` repository now presents GPUI as a standalone, Apache-2.0 framework "from the creators of Zed and Delta" (repo). It has its own site with docs on accessibility and testing, and AccessKit examples. Unreleased notes add `aria_*` props, layer-shell fixes, and a wgpu renderer on Linux that tries Vulkan first (repo release notes). A pull request adding a real CPU renderer (`gpui_software`, zed#63936) was **closed without merging** (metadata), so the CPU fallback is still Mesa's software Vulkan or GL. A secondary source dates the split to 2026-12-09 and says Zed paused community-facing GPUI work in February 2026; neither was verified. The earlier GPUI proof should be re-read against the standalone repository.
- **Xilem 0.5** (2026-12-03): a "transitory release" with subwindows (menus, tooltips) and property cascading (repo). No change to its fundamentals.
- **iced 0.14** (2025-12-07) added reactive rendering, an animation API, input methods, hot reloading, headless testing and time-travel debugging (repo). It is a year old, so the earlier set-aside saw it (inferred). Its accessibility status was not verified. Not worth reopening unless COSMIC's accessibility work lands.
- **Freya 0.4 to 0.6.** It dropped Dioxus in 0.4 for its own reactive core (repo). Still one main maintainer (2,655 of about 2,700 commits). No change that answers why it was set aside.
- **Makepad 2.** It moved further from goal 4, adding the Splash runtime script language in February 2026 (search summary).
- **Slint.** Still requires the `.slint` language as of 1.19 (search summary of docs.rs). No change.
- **Vizia 0.5** (2026-12-12): incremental (repo). **Floem**: no release since 2024-11. **egui 0.38**: no change in kind.

None of the set-aside projects deserves a proof under the widened goals.

## 5. Ideas worth borrowing

1. **An agent driver as a platform service (Exact, Rune, Uno).** All three expose the same few verbs: get the tree, take a screenshot, tap or click by a stable id, type, read state. Exact adds a **controllable clock**, so animations and timers are deterministic under test, and `perf`. Rune makes **headless rendering** a feature of every app. Uno's App MCP serves the live visual tree, data bindings and screenshots over MCP (Uno's own marketing). For us, this belongs in the framework, so every app gets it with no work by its developer (D51), and in the compositor for apps not built with our framework.
2. **Stable automation ids that double as accessibility ids.** Exact's `testId` and Rune's `.key()` are used for identity, tests, agent targeting and the accessibility tree at once.
3. **A one-command verify report (Exact).** It checks light and dark mode, widths, text-size overflow, accessibility trees and scroll feel, and maps every node back to its source line. This would be a good release gate for apps in our store.
4. **CPU-first start-up (Rune).** Paint frame 1 on the CPU while the GPU initialises, then hand over, and stay on the CPU when only a software adapter exists. This answers both D48's start-up time and D40's CPU fallback with one mechanism.
5. **Platform style as a theme package of lookless controls (FerroUI, Avalonia, WinUI).** Controls carry behaviour only; a theme carries templates, resources and transitions. KDE's **Union** goes further: one CSS-based style engine feeds both of KDE's toolkits, and it ships in Plasma 6.7 (search summary). For us: one style definition, one engine, every framework we host reads it, GTK apps included through our GTK theme.
6. **"Platform tell" as a bug category (Exact).** A report that a screen does not look native to someone who knows the platform. As the platform vendor, we should invite these reports.
7. **High-frequency values that skip the view (Rune's `Live<T>`).** Scroll, zoom and meters bind straight to the renderer, with no view rebuild per frame. Good for battery (goal 9).
8. **Contribution policy written for agents (Exact).** A paste-in brief for contributors' agents, with size limits, one change per pull request, and review by agents from several model families. Useful for our own repository and for the framework we ship. Rune shows the opposite policy, issues only, and that would block us upstream.
9. **Agent-generated UI as data (A2UI, json-render).** Agents emit a component tree as data, and the host renders it with its own components. This may suit agent-built panels on our desktop, but it is not a toolkit.
10. **Versioning and platform tiers (Valdi 1.0).** An explicit public-API promise, a deprecation window of one minor release and 90 days, and named platform tiers. A model for how we promise stability to outside developers.

## 6. What we could not find out, and searches that came up empty

**Not verified:**

- Linux accessibility in Exact: AccessKit is a dependency of the Linux host, but nothing says Orca works.
- Whether Exact's live replacement keeps app state.
- Whether Rune's macOS and Windows hosts are as complete as Linux. Its README lists them, but we found no per-platform status table.
- FerroUI on Wayland: accessibility and real-GPU use.
- iced 0.14's accessibility.
- The accessibility of Avalonia and Uno on Wayland.
- Whether Compose has native Wayland in 1.13.
- The date of the GPUI split and Zed's February 2026 statement about community work.
- Amazon Vega's renderer.
- Snow UI, Pangui, Kuikly (Tencent) and ArkUI-X on Linux: not checked or not found.

**Searches that found nothing new:**

- A Linux or custom-platform backend for official React Native from Meta or Microsoft: none.
- Lynx on Linux: none.
- ArkUI-X on Linux desktops: none.
- Tauri with a non-webview renderer: none.
- NativeScript on Linux: none.
- A SolidJS native desktop renderer other than GPUIX: none.
- A 2026 "Show HN" for a Rust UI toolkit other than Rune: none.
- A Slint API without `.slint`: none.

**Blind spots:**

- Projects announced only on social media or Discord, closed betas, and anything published in the last week or two, which search engines may not have indexed. Exact and Rune each gained thousands of stars within weeks, so a launch in the next month could matter just as much.
- The Chinese ecosystem (Tencent, Alibaba, Huawei, ByteDance beyond Lynx), which we searched only in English.
- Commercial toolkits that are not open source.
- Every find was judged from its own README. None was built. All four shortlisted projects are months old and partly written by agents, so their documentation may run ahead of their code.
