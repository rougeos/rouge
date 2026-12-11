# Compositor spike: a headless Smithay compositor for agent desktops

Status: **proof of concept**, December 2026. Not production code. It answers one question from
[specs/02-desktop-environment.md](../../specs/02-desktop-environment.md) (sections 2, 5 and 8): can we build
our own compositor on upstream Smithay, run one headless instance per agent, give it a modern look,
and what does an agent desktop cost?

## How to set up and run

The spike runs in a Fedora 44 Linux machine with no display and no GPU (an OrbStack machine on an
Apple Silicon Mac was used: aarch64, 9 vCPUs shared with other machines, 16 GB).

```sh
bash dev/setup.sh                 # packages (dnf), rustup, subuid ranges for rootless Podman
cargo build --release             # the one build command; toolchain pinned in rust-toolchain.toml
```

Run a desktop and drive it:

```sh
export XDG_RUNTIME_DIR=/run/user/$(id -u)
dbus-run-session -- target/release/compositor-spike --socket agent-1 --renderer auto --size 1920x1080 &
target/release/spikectl --control $XDG_RUNTIME_DIR/agent-1.ctl spawn gnome-calculator
target/release/spikectl --control $XDG_RUNTIME_DIR/agent-1.ctl list
target/release/spikectl --control $XDG_RUNTIME_DIR/agent-1.ctl type '12*34'
target/release/spikectl --control $XDG_RUNTIME_DIR/agent-1.ctl screenshot out.png
```

Single-app mode (one app full-size, no shell; the compositor exits when the app exits):

```sh
target/release/compositor-spike --app gnome-calculator
```

Options: `--renderer auto|gpu|llvmpipe|pixman`, `--size WxH`, `--scale F` (fractional),
`--socket NAME`, `--control PATH`, `--no-effects`, `--spawn 'cmd'` (repeatable), `--app PROGRAM ARGS...`.
`SPIKE_ANIM_SLOWMO=4` slows animations for frame capture.

Every result below is reproduced by a script in `dev/` (`step2-control.sh`, `step3-compare.sh`,
`step4-look.sh`, `step5-isolation.sh`, `step5-measure.sh`, `step6-damage.sh`, `step7-stream-lock.sh`,
`scale-check.sh`, `cloud-check.sh`). Their output is in `results/`.

### Code layout

| File | What it does |
| --- | --- |
| `src/main.rs` | Arguments, Wayland socket, the virtual output, single-app mode (pidfd watch), child spawning. |
| `src/state.rs` | Compositor state and protocol handlers: xdg-shell (toplevels, popups), layer-shell, xdg-decoration, shm, linux-dmabuf, seat (keyboard, pointer), data-device, primary selection, wlr and ext data-control (clipboard), fractional-scale, viewporter, single-pixel-buffer, xdg-output. Floating cascade placement. |
| `src/render.rs` | Renderer selection (GPU render node, else llvmpipe, else pixman), scene building, damage-driven repaint into one persistent offscreen buffer, read-back for screenshots. |
| `src/effects.rs` | GLSL for rounded corners (texture shader) and the drop shadow (pixel shader). |
| `src/anim.rs` | Open and close animation curves; close animation snapshots. |
| `src/control.rs` | The control socket: JSON protocol, input injection, screenshots, frame stream, take-over lock. |
| `src/bin/spikectl.rs` | Command-line client. |

### Control protocol

A Unix socket (default `$XDG_RUNTIME_DIR/<wayland socket>.ctl`), one JSON object per line in each
direction. Requests (`cmd`): `info`, `list` (id, app_id, title, geometry, focus, client pid), `stats`,
`screenshot` (`window` optional; PNG returned inline as base64, or written server-side when `path` is
given), `pointer_move`, `click`, `button`, `scroll`, `key` (`ctrl+shift+c`), `type` (US layout, ASCII),
`focus`, `close`, `spawn`, `record` (dump the next N drawn frames as PNGs), `subscribe` (the connection
becomes a stream of `{"event":"frame","seq","damage",["png_base64"]}`), `lock`/`unlock` (take-over),
`debug_tint`, `quit`. Input requests carry `"source":"agent"` (default) or `"human"`.

## Results by step

| Step | Status | Evidence |
| --- | --- | --- |
| 1. Headless compositor | **Works**, dmabuf untested | Every result below. One virtual output of any size and fractional scale; CPU rendering. xdg-shell toplevels and popups, layer-shell, wl_shm, seat (keyboard, pointer), clipboard (data-device, primary selection, wlr and ext data-control), xdg-decoration (server-side preferred), fractional-scale and viewporter (GTK4 used both at scale 1.5: `results/scale-1.5-llvmpipe/protocols.txt`). linux-dmabuf v3 is advertised but **import is untested**: the machine has no `/dev/dri` and no `/dev/udmabuf`, so no client can allocate a dmabuf. Layer-shell is implemented but I ran no layer-shell client. Clipboard globals exist; I did not run a copy/paste test. |
| 2. Control channel | **Works** | `results/step2-llvmpipe/`, `results/step2-pixman/`: foot and GNOME Calculator launched through `spawn`; text typed into the terminal (`output.png` shows the echoed line and its output `42`); `12*34` typed into Calculator (shows `408`); pointer clicks on Calculator's buttons `7 × 6 =` (`window-calculator-clicked.png` shows `42`); click-to-focus; per-window and whole-output PNGs; close through the channel (`list-after-close.json`). I looked at every PNG named here. |
| 3. Two rendering paths | **Works** | `results/step3/`: same scene (foot + Calculator, effects off) on OpenGL ES/llvmpipe and on pixman: 0 pixels differ by more than 1/255; 80.6% differ by exactly 1/255 (rounding of the background colour). `diff-x8.png` is the amplified difference. |
| 4. Modern look | **Works on OpenGL ES; partial on pixman** | `results/step4-llvmpipe/`: `still.png` and `corner-zoom.png` (anti-aliased 12 px rounded corners clipping every surface of the window, including GTK's client-side shadow; large soft shadow, sigma 22 px, offset 10 px, cut out under the window); `open-sheet.png` and `close-sheet.png` (frame sequences, captured with animations slowed 4x: scale 0.88→1 with ease-out-cubic and fade in over 260 ms; scale 1→0.88 with ease-in-cubic and fade out over 200 ms from a snapshot of the last frame). `results/step4-pixman/`: the same open and close animations work on pixman (scale and alpha come for free); **no rounded corners and no shadow** on pixman. |
| 5. Isolation and cost | **Works** (isolation); numbers below | `results/step5-isolation/isolation.txt`: three desktops, three different session buses, a Calculator in each. GNOME Text Editor (a single-instance GApplication) launched in agent-b opens in agent-b; with two desktops on **one** bus, launching it in `shared-y` produced no window there and the request went to the instance already running in `shared-x`. |
| 6. Damage-driven rendering | **Works** | `results/step6-llvmpipe/`, `results/step6-pixman/`: over 5 s idle with a terminal open, 0 repaints and 0 frame-stream events; typing one character drew 1 frame whose damage was one 12×13 px rectangle (0.008% of the output). `tinted-after-typing.png`/`tinted-zoom.png`: with Smithay's TINT debug flag switched on just before typing, only the repainted cell is tinted green in the persistent framebuffer. Idle desktops in step 5 also showed 0 wake-ups per second. |
| 7. Stretch: frame stream and take-over lock | **Works** | `results/step7-llvmpipe/stream-lock.txt`: a `subscribe --png` client receives one event per drawn frame with damage rectangles and the PNG; after `lock`, agent input is refused (`input refused: a human has taken over this desktop`), `--human` input is accepted, and `unlock` restores agent input. |
| Owner's addition: renderer selection | **Works for llvmpipe and pixman; GPU path untested** | `--renderer auto` tries an EGL device with a DRM render node, then llvmpipe, then pixman. Only the last two could be exercised. |
| Owner's addition: single-app mode | **Works with caveats** | `--app PROGRAM`: effects off, the app is configured maximized to the output size, and the compositor exits when the app exits (pidfd, no polling). Exit-on-app-exit is verified (container gone about 400 ms after the app closed, `results/cloud-check-llvmpipe/cloud-check.txt`). Full-size layout is **not verified**: see the note below. |
| Owner's addition: cloud check | **Works with caveats** | `results/cloud-check-llvmpipe/cloud-check.txt`: rootless Podman, `--network=none --cap-drop=all --security-opt=no-new-privileges`, no devices (`/dev` has no `dri`), effective capabilities 0, running as the unprivileged host user. From outside the container, the control socket in a bind-mounted directory answered `info` (OpenGL ES on llvmpipe) and `list` (Calculator, pid inside the container), and accepted typed input; closing the only app made the compositor and the container exit. The screenshot (`single-app-in-container.png`) shows only the background: the app had not drawn yet (see below). |

**Single-app mode, first attempt.** In the first container run the window list showed Calculator with
size 0 and the screenshot was empty. Two causes: the machine was at load average 80–90 (GTK took about 40 s
to show its first frame), and a bug: the first `configure` was sent before the single-app size was set,
so the app chose its own size. The bug is fixed in the source (`new_toplevel` sets the size before the
first configure), but the rebuild could not be re-tested: the shared machine was out of memory and
swapping, and I stopped there. To verify: `cargo build --release && bash dev/cloud-check.sh llvmpipe`
(the script now waits up to 2 minutes for the app to draw).


**Orchestrator re-run, after the rebuild (2026-12-10).** `dev/cloud-check.sh llvmpipe` was run again
with the rebuilt binary. Confirmed: the app drew 2.8 s after the control socket came up, typed input
reached it (`single-app-in-container.png` shows `7×6 = 42`), and the container exited about 600 ms after
the app closed. **Not fixed: full-size layout.** The window list reports Calculator at 360×616 at the
top-left of a 1920×1080 output, and the screenshot shows the same, so the app is still not sized to the
output in single-app mode.

## Measurements

Release build, 1920×1080 at scale 1, aarch64, 10 s sampling windows. Script: `dev/step5-measure.sh`;
raw output: `results/step5-measure-*/measure.txt`. "Wake-ups" are context switches of all the
process's threads per second (voluntary plus involuntary), read from `/proc`; `perf` is not permitted in
the machine.

**Contention warning.** The OrbStack VM is shared with other agents' builds. During every measurement
the load average was **37–45 on 9 vCPUs** (it later reached 90), and the VM was swapping. Idle numbers
(zero is zero) and memory are trustworthy, although resident memory reads low under swap pressure. **All
CPU, frame-rate, frame-time and start-up numbers for active work are upper bounds** and noisy: frame rates
are lower and frame times longer than on an idle machine. Real-GPU numbers could not be measured: there
is no GPU in the machine.

| Per desktop | OpenGL ES on llvmpipe (effects on) | pixman (no corners or shadow) |
| --- | --- | --- |
| Idle CPU, empty desktop | **0.0%** | **0.0%** |
| Idle wake-ups per second, empty desktop | **0** | **0** |
| Idle with GNOME Calculator open (after GTK's 10 s caret-blink timeout) | 0.0% CPU, 0 wake-ups, 0 frames | 0.0% CPU, 0 wake-ups, 0 frames |
| Threads | 20 (llvmpipe workers) | 1 |
| Compositor resident memory (RSS / PSS), empty | 115–173 MB / 72–129 MB | **14.6 MB / 10.4 MB** |
| Compositor RSS / PSS with Calculator | 117–177 MB / 63–122 MB | 17.1 MB / 11.4 MB |
| CPU while a 250×250 shm client animates at 60 fps (weston-simple-shm) | 26–28% of a core, 41–48 fps reached, 3,700 wake-ups/s | **2.6%**, 55 fps, 112 wake-ups/s |
| CPU while a 1600×900 terminal scrolls continuously (`yes` in foot) | 55–150% of a core at only 5–18 fps | **5.4%** at 38 fps |
| Time from process start to first frame, median of 5 (range) | 356 ms (211–1,112) | 52 ms (50–281) |
| Time from start to first frame showing a terminal spawned at start, median (range) | 544–563 ms (364–1,255) | 801 ms (241–4,154), dominated by foot's own start-up under load |

The app, not the compositor, dominates a desktop's memory: GNOME Calculator alone is 203–277 MB RSS
(173–205 MB PSS) on either path, and the desktop's own dbus-daemon is 3–4 MB.

Variants of the llvmpipe path (`results/step5-measure-llvmpipe-lp2/`, `-noeffects/`):

| llvmpipe variant | Threads | Compositor RSS | shm client CPU | scrolling terminal CPU / fps |
| --- | --- | --- | --- | --- |
| default (16 workers) | 20 | 115–177 MB | 26% | 55–150% / 5–18 |
| `LP_NUM_THREADS=2` | 6 | 136–146 MB | 28% | 59% / 7 |
| effects off (`--no-effects`) | 20 | 122–132 MB | 19% | 60% / 14 |

So the effects shaders are not what makes llvmpipe expensive, and fewer llvmpipe threads save few
megabytes. The per-frame cost of the llvmpipe path is mostly fixed overhead (thread fan-out and
synchronisation for every draw, buffer upload into GL textures) rather than pixels. I could not profile
it further (`perf` not permitted); `stats.total_build_us` separates buffer import from drawing for a
future run on a quiet machine.


## Smithay revision

Pinned to Smithay `master` at **`18f064c34da9d5d4aa32f0ba44408e5934f2475c`** (2026-12-09, "ci: Replace
hand rolled cache with Swatinem/rust-cache"), by git revision in `Cargo.toml`; `Cargo.lock` pins
everything else. Why not the crates.io release: 0.7.0 is from 2025-06-24, about 18 months and many
breaking changes behind master (the `Dispatch2` / single `delegate_dispatch2!` delegation,
`with_committed_state`, the new `decoration_destroyed` and DnD handler split, ext-data-control,
wl_seat v10). niri and cosmic-comp also pin git revisions. The revision was the head of master on the
day; I did not find a more "recommended" revision than that. It built and worked first time with Rust
1.100.1.

## Gaps and bugs hit in Smithay, and how they were handled

| # | What | Smithay or us | How it was handled |
| --- | --- | --- | --- |
| 1 | `TextureMapping::flipped()` on the GLES renderer always returns `true` (`gles/texture.rs`), but an offscreen renderbuffer rendered with `Transform::Normal` is already top-down in memory. Honouring the flag made every OpenGL ES screenshot upside down (`results/` first run). | Smithay (an API trap at least; I did not check whether it is intended for EGL surfaces) | The OpenGL ES read-back ignores the flag. Worth an upstream issue after checking intent. |
| 2 | `PixmanFrame` exposes no target image, no mask and no custom-draw hook, so a render element cannot clip to a rounded rectangle or draw a blurred shadow on the pixman path. | Smithay (missing feature) | Not worked around: pixman draws no corners and no shadow. Two workarounds exist (see step 4) but each costs code and memory. |
| 3 | The custom texture shader docs say the source must contain a line `//_DEFINES`; the code replaces `//_DEFINES_` (with the trailing underscore). | Smithay (doc bug) | Used `//_DEFINES_`. |
| 4 | linux-dmabuf can only be offered as v3 (no feedback) without a DRM main device, and there is no dmabuf allocator in the test machine (no `/dev/dri`, no `/dev/udmabuf`). | Environment | The global is advertised with the renderer's import formats; import is untested (see step 1). |
| 5 | `Erroneous EGL call didn't set EGLError` warning at every llvmpipe start. | Smithay/Mesa, harmless | Ignored. |
| 6 | API churn since 0.7.0 (single `delegate_dispatch2!`, `with_committed_state`, new mandatory `XdgDecorationHandler::decoration_destroyed`, DnD handler split). Smithay's own examples on master are the only up-to-date reference. | Smithay (expected for a git dependency) | Followed `smallvil`/`anvil` at the pinned revision. Budget a day per Smithay bump. |
| 7 | `OutputDamageTracker::new(size, scale, ..)` must be given the output scale; I first passed 1.0 and fractional-scale output was garbled (wrong sizes, stale shadows). | Us | Fixed: `results/scale-1.5-llvmpipe/output.png` (after the fix) shows foot and Calculator at the right size, sharp, with rounded corners. **Remaining bug at fractional scale:** the drop shadow is drawn at the wrong position and size (dark rectangles above the windows), probably a logical/physical coordinate mix-up in the shadow element. Not fixed; the shadow is correct at scale 1. |
| 8 | A client started for one compositor instance can connect to a later instance that reuses the same socket name (seen when an app started slowly under load and its compositor had already quit). | Us / design | Agent desktops must use unique socket names (and per-desktop runtime directories). Not implemented in the spike. |
| 9 | No popup grabs, no pointer cursor drawing, no keyboard repeat, US-layout-only text injection, no `xdg-activation`, `text-input-v3` or cursor-shape. | Spike scope | Not needed for the questions asked; Smithay has all of them. |


## How much code

Rust in `src/` (written for the spike unless noted), counted with `wc -l` including comments:

| File | Lines |
| --- | --- |
| `src/render.rs` | 1,027 |
| `src/state.rs` | 724 |
| `src/control.rs` | 564 |
| `src/main.rs` | 244 |
| `src/bin/spikectl.rs` | 143 |
| `src/effects.rs` (mostly GLSL) | 133 |
| `src/anim.rs` | 59 |
| **Total** | **2,894** |

Test harness in `dev/` (shell and Python): 571 lines.

About 350 of those lines (protocol handler wiring and the input/focus pattern in `state.rs` and
`control.rs`) follow `smallvil` and `anvil` closely; the rest (renderer selection, the scene and damage
pipeline, effects, animations, read-back, control channel, single-app mode) is new. Smithay supplied all
protocol implementations, both renderers, the damage tracker, and `Space`/`PopupManager`/layer maps.
The shell scripts and Python helpers in `dev/` are test harness, not product code.
The whole spike, including the measurement harness, was written in one agent session.


## Adding a DRM/KMS backend

The headless backend is two things: `Gfx` (a renderer plus an offscreen framebuffer and a damage
tracker) and a 60 Hz pacing timer in `Comp::schedule_redraw`. The scene builder (`build_scene`) and the
render elements (`OutElem<R>`, `Clip`, `Shadow`) are generic over the renderer and do not know where
frames go. A DRM/KMS backend would add a `backend/drm.rs` beside them with:

- a session through libseat and device discovery through udev (Smithay `backend_session_libseat`,
  `backend_udev`);
- per GPU: `DrmDevice`, a GBM allocator and a `GlesRenderer` on an `EGLDisplay` for that device
  (a `GpuManager`/`MultiRenderer` for more than one GPU);
- per connector: an `Output` and a `DrmCompositor`, whose `render_frame` takes the same element list
  and handles planes, cursor plane and direct scan-out;
- frame scheduling driven by page-flip (vblank) events instead of the timer, and presentation-time
  feedback;
- libinput for real input, feeding the same seat code the control channel uses today;
- linux-dmabuf v4 feedback naming the render node and scan-out tranches;
- output hot-plug and mode setting.

`render.rs` already contains the first piece a GPU path needs: `--renderer gpu` opens an EGL device
backed by a DRM render node (`EGLDevice::enumerate`, `try_get_render_node`). That path is written but
**untested**: the test machine has no `/dev/dri`. On a machine with a GPU, `--renderer auto` picks it first.


## Assessment

**The per-agent-process design works, and it is cheap when idle.** One binary, one process per agent
desktop, each with its own Wayland socket, control socket and session bus, gave clean isolation (the
single-instance app test shows why the separate bus is required, not optional). An idle agent desktop costs
nothing in CPU: zero frames, zero wake-ups, no timers, with or without an app open. A small change repaints
only its own pixels. The same process runs unchanged in a rootless, unprivileged container with no devices
and no network, driven from outside through a bind-mounted control socket. Smithay supplied every protocol
needed; about 2,900 lines of our own code got here, and nothing in Smithay blocked the design.

**The cost of an agent desktop is the apps, not the compositor.** GNOME Calculator alone is 200–280 MB RSS;
the compositor is 15 MB (pixman) or about 120–175 MB (llvmpipe). Fleet planning should be done per app.

**Which renderer for agent desktops.** On a machine with a GPU, use the GPU (`--renderer auto` picks it
first; untested here). Without a GPU, the evidence points to **pixman, not llvmpipe, as the default for
agent desktops**: about 8x less memory per desktop, one thread instead of 20, and 10–15x less CPU per drawn
frame on the workloads measured (contended-machine numbers, so the ratio is indicative, not exact). llvmpipe
is the only software path with the modern look (rounded corners, shadows) and is pixel-identical without
effects, so it suits a human-visible session on a GPU-less machine, or a desktop someone is actively
watching. An agent mostly needs screenshots and input; it does not need shadows. The open/close animations
work on pixman too. If the owner wants the modern look on GPU-less agent desktops, the next step is to
profile llvmpipe on a quiet machine (I suspect per-draw thread fan-out and texture upload, not the shaders,
since `--no-effects` barely helped), or to add corner masks and a nine-patch shadow to the pixman path,
which needs a small Smithay change (gap 2).

**Risks.** Tracking Smithay `master` means periodic API churn. The GPU path, dmabuf import, layer-shell
clients, popup grabs and the clipboard were not exercised. Measured frame rates under load are pessimistic.

## Attribution and licensing

The protocol handler wiring in `src/state.rs` and parts of the input code follow Smithay's example
compositors `smallvil` and `anvil` (MIT, Copyright (c) 2017 Victor Berger and Smithay contributors).
Everything else was written for this spike. Dependencies are MIT or Apache-2.0 (Smithay and its
dependencies, serde, serde_json, png, base64, tracing, libc). No code was taken from niri or
cosmic-comp.
