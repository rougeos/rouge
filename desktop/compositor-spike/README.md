# Compositor spike: a headless Smithay compositor for agent desktops

Status: **proof of concept**, December 2026. Not production code. It answers one question from
[specs/02-desktop-environment.md](../../specs/02-desktop-environment.md) (sections 2, 5 and 8): can we build
our own compositor on upstream Smithay, run one headless instance per agent, give it a modern look,
and what does an agent desktop cost?

## How to set up and run

The spike was first built and run in a Fedora 44 machine with no display and no GPU (an OrbStack
machine on an Apple Silicon Mac: aarch64, 9 vCPUs shared with other machines, 16 GB). The second round
ran in the GPU development VM ([desktop/dev/gpu-vm/](../dev/gpu-vm/README.md): Fedora 45 aarch64, 6
vCPUs, 12 GiB, OpenGL ES 3.0 through virgl), which adds the GPU path, the DRM/KMS backend and the
measurements below. In that VM: `desktop/dev/gpu-vm/sync`, then build and run in the copy under
`~/work/` (the shared folder is too slow to build from).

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

On a display (DRM/KMS, in the GPU VM; the text console must be stopped first, as the gpu-vm
`compositor` script does for sway):

```sh
sudo systemctl stop kmsconvt@tty1.service && sudo chvt 1
LIBSEAT_BACKEND=seatd dbus-run-session -- target/release/compositor-spike --kms --spawn foot --spawn gnome-calculator
```

Options: `--renderer auto|gpu|llvmpipe|pixman`, `--size WxH`, `--scale F` (fractional),
`--socket NAME`, `--control PATH`, `--no-effects`, `--spawn 'cmd'` (repeatable), `--app PROGRAM ARGS...`,
`--kms` (show on the display instead of headless; the output takes the connector's mode).
`SPIKE_ANIM_SLOWMO=4` slows animations for frame capture. `SPIKE_SOFTWARE_DMABUF=1` offers linux-dmabuf
on the software paths too (off by default, see gap 10).

Every result below is reproduced by a script in `dev/` (`step2-control.sh`, `step3-compare.sh`,
`step4-look.sh`, `step5-isolation.sh`, `step5-measure.sh`, `step6-damage.sh`, `step7-stream-lock.sh`,
`step8-extras.sh`, `scale-check.sh`, `single-app-check.sh`, `gpu-dmabuf.sh`, `cloud-check.sh`;
`kms-input.py` injects kernel input events for the `--kms` check). Their output is in `results/`.
Results whose directory ends in `-gpu`, and every measurement, come from the GPU VM; the others
from the first round.

### Code layout

| File | What it does |
| --- | --- |
| `src/main.rs` | Arguments, Wayland socket, the virtual output, single-app mode (pidfd watch), child spawning. |
| `src/state.rs` | Compositor state and protocol handlers: xdg-shell (toplevels, popups), layer-shell, xdg-decoration, shm, linux-dmabuf, seat (keyboard, pointer), data-device, primary selection, wlr and ext data-control (clipboard), fractional-scale, viewporter, single-pixel-buffer, xdg-output. Floating cascade placement. |
| `src/render.rs` | Renderer selection (GPU render node, else llvmpipe, else pixman), scene building, damage-driven repaint into one persistent offscreen buffer (or, with `--kms`, to the display), read-back for screenshots. |
| `src/drm.rs` | The `--kms` backend: libseat session, GPU and connector discovery, GBM and EGL on the display's device, a `DrmOutput` for one connector, page-flip events, libinput, session pause and resume. |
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
| 1. Headless compositor | **Works** | Every result below. One virtual output of any size and fractional scale; GPU or CPU rendering. xdg-shell toplevels and popups (with popup grabs since the second round), layer-shell, wl_shm, linux-dmabuf (v4 with feedback on the GPU path), seat (keyboard, pointer), clipboard (data-device, primary selection, wlr and ext data-control), xdg-decoration (server-side preferred), fractional-scale and viewporter (GTK4 used both at scale 1.5: `results/scale-1.5-llvmpipe/protocols.txt`). dmabuf import, a layer-shell client, popups and the clipboard were exercised in the GPU VM: see the GPU path and step 8 rows. |
| 2. Control channel | **Works** | `results/step2-llvmpipe/`, `results/step2-pixman/`, and on the GPU `results/step2-gpu/`: foot and GNOME Calculator launched through `spawn`; text typed into the terminal (`output.png` shows the echoed line and its output `42`); `12*34` typed into Calculator (shows `408`); pointer clicks on Calculator's buttons `7 × 6 =` (`window-calculator-clicked.png` shows `42`); click-to-focus; per-window and whole-output PNGs; close through the channel (`list-after-close.json`). I looked at every PNG named here. |
| 3. Two rendering paths | **Works** | `results/step3/`: same scene (foot + Calculator, effects off) on OpenGL ES/llvmpipe and on pixman: 0 pixels differ by more than 1/255; 80.6% differ by exactly 1/255 (rounding of the background colour). `diff-x8.png` is the amplified difference. |
| 4. Modern look | **Works on OpenGL ES; partial on pixman** | `results/step4-llvmpipe/` and, identical on the GPU, `results/step4-gpu/`: `still.png` and `corner-zoom.png` (anti-aliased 12 px rounded corners clipping every surface of the window, including GTK's client-side shadow; large soft shadow, sigma 22 px, offset 10 px, cut out under the window); `open-sheet.png` and `close-sheet.png` (frame sequences, captured with animations slowed 4x: scale 0.88→1 with ease-out-cubic and fade in over 260 ms; scale 1→0.88 with ease-in-cubic and fade out over 200 ms from a snapshot of the last frame). `results/step4-pixman/`: the same open and close animations work on pixman (scale and alpha come for free); **no rounded corners and no shadow** on pixman. |
| 5. Isolation and cost | **Works** (isolation); numbers below | `results/step5-isolation/isolation.txt`: three desktops, three different session buses, a Calculator in each. GNOME Text Editor (a single-instance GApplication) launched in agent-b opens in agent-b; with two desktops on **one** bus, launching it in `shared-y` produced no window there and the request went to the instance already running in `shared-x`. |
| 6. Damage-driven rendering | **Works** | `results/step6-llvmpipe/`, `results/step6-pixman/`: over 5 s idle with a terminal open, 0 repaints and 0 frame-stream events; typing one character drew 1 frame whose damage was one 12×13 px rectangle (0.008% of the output). `tinted-after-typing.png`/`tinted-zoom.png`: with Smithay's TINT debug flag switched on just before typing, only the repainted cell is tinted green in the persistent framebuffer. Idle desktops in step 5 also showed 0 wake-ups per second. |
| 7. Stretch: frame stream and take-over lock | **Works** | `results/step7-llvmpipe/stream-lock.txt`: a `subscribe --png` client receives one event per drawn frame with damage rectangles and the PNG; after `lock`, agent input is refused (`input refused: a human has taken over this desktop`), `--human` input is accepted, and `unlock` restores agent input. |
| GPU path (headless, `--renderer gpu`) | **Works** | In the GPU VM: `OpenGL ES on virgl`, EGL device platform on `/dev/dri/renderD128`, OpenGL ES 3.0. Steps 2 and 4 rerun on it give the same pictures as llvmpipe (`results/step2-gpu/`, `results/step4-gpu/`; I looked at `output.png`, `window-calculator-clicked.png`, `still.png`, `corner-zoom.png`, `open-sheet.png`). The read-back needs the same "ignore the flipped flag" treatment as on llvmpipe (gap 1), and the corner shader's `gl_FragCoord` needs no flip either. Effects shaders compile unchanged on virgl. |
| GPU path: dmabuf import | **Works** (after a fix) | `results/gpu-dmabuf-gpu/dmabuf.txt`: weston-simple-egl, weston-simple-dmabuf-egl, GNOME Calculator with GTK4's default (Vulkan, on Venus), `ngl` and `vulkan` renderers, and vkcube all commit dmabufs, and every import succeeds (0 failures); `cairo` uses shm. Screenshots of each are in that folder. **Before the fix** (linux-dmabuf v3 with no feedback), Mesa clients could not find their device and EGL fell back to zink, and GTK4's default renderer drew Calculator with no labels or icons (`results/gpu-gsk-before-dmabuf-feedback/`: `calc-default.png` against `calc-ngl.png`). Fix: v4 with default feedback naming the render node (gap 11). |
| 8. Second round: layer shell, popups, clipboard | **Works** | `results/step8-extras-gpu/`: waybar as a layer-shell top bar (`layer-shell.png`); GNOME Calculator's main menu opens as an xdg popup (`popup.png`) and a click outside dismisses it (`popup-dismissed.png`), which needed popup grabs, now implemented as in anvil; clipboard between clients: wl-copy → wl-paste, GTK Calculator's ctrl+c → wl-paste (`42`), wl-copy → ctrl+shift+v in foot (`paste-into-foot.png` shows the pasted command and its output `pasted-into-foot-42`). |
| 9. Second round: DRM/KMS backend (`--kms`) | **Works** | In the GPU VM, on its display (`Virtual-1`, 1280×800). `results/kms-gpu/host-two-windows.png`: host-side screenshot (gpu-vm `screenshot`) of foot and GNOME Calculator with rounded corners, shadows and the square pointer, shown in the UTM window. `host-after-libinput.png` and `readback-after-libinput.png`: kernel input events injected through uinput (`dev/kms-input.py`) moved the pointer onto foot, clicked it (raised and focused), and typed a command that ran (`typed-through-libinput-42`). Frames are page-flip driven: 0 flips over 5 s idle (one stray), 105 flips in 5 s (21 per second) while weston-simple-shm animated, which is the rate at which this VM completes flips. Host screenshots look washed out: the VM's display path sRGB-encodes every compositor's frames (gap 12). |
| Owner's addition: renderer selection | **Works on all three paths** | `--renderer auto` tries an EGL device with a DRM render node, then llvmpipe, then pixman. In the GPU VM, `--renderer gpu` and `auto` pick `OpenGL ES on virgl` on `/dev/dri/renderD128` (`results/step2-gpu/info.json`). |
| Owner's addition: single-app mode | **Works** | `--app PROGRAM`: effects off, the app is configured maximized to the output size, and the compositor exits when the app exits (pidfd, no polling). Exit-on-app-exit is verified (container gone about 400 ms after the app closed, `results/cloud-check-llvmpipe/cloud-check.txt`). Full-size layout is **fixed and verified** in the GPU VM: GNOME Calculator and GNOME Text Editor fill the 1920×1080 output at 0,0 on the GPU path (`results/single-app-gpu/`), and Calculator does on llvmpipe (`results/single-app-llvmpipe/`; Text Editor did not map within the script's 30 s there, not investigated). See the note below. |
| Owner's addition: cloud check | **Works with caveats** | `results/cloud-check-llvmpipe/cloud-check.txt`: rootless Podman, `--network=none --cap-drop=all --security-opt=no-new-privileges`, no devices (`/dev` has no `dri`), effective capabilities 0, running as the unprivileged host user. From outside the container, the control socket in a bind-mounted directory answered `info` (OpenGL ES on llvmpipe) and `list` (Calculator, pid inside the container), and accepted typed input; closing the only app made the compositor and the container exit. The screenshot (`single-app-in-container.png`) shows only the background: the app had not drawn yet (see below). |

**Single-app mode, first attempt.** In the first container run the window list showed Calculator with
size 0 and the screenshot was empty. Two causes: the machine was at load average 80–90 (GTK took about 40 s
to show its first frame), and a bug: the first `configure` was sent before the single-app size was set,
so the app chose its own size. The bug is fixed in the source (`new_toplevel` sets the size before the
first configure), but the rebuild could not be re-tested: the shared machine was out of memory and
swapping, and I stopped there. To verify: `cargo build --release && bash dev/cloud-check.sh llvmpipe`
(the script now waits up to 2 minutes for the app to draw).


**Fixed in the second round.** With `WAYLAND_DEBUG` (`dev/single-app-check.sh`) the cause showed:
the first configure was right (1920×1080, maximized and tiled), but GNOME Calculator then asks to
unmaximize (it restores its saved window state) and the compositor obeyed, sending a configure with
size 0×0, so the app picked its own size. In single-app mode the compositor now refuses unmaximize
and keeps the full-size state; `results/single-app-gpu/calculator.png` shows it filling the output.

**Orchestrator re-run, after the rebuild (2026-12-10).** `dev/cloud-check.sh llvmpipe` was run again
with the rebuilt binary. Confirmed: the app drew 2.8 s after the control socket came up, typed input
reached it (`single-app-in-container.png` shows `7×6 = 42`), and the container exited about 600 ms after
the app closed. **Not fixed: full-size layout.** The window list reports Calculator at 360×616 at the
top-left of a 1920×1080 output, and the screenshot shows the same, so the app is still not sized to the
output in single-app mode.

## Measurements

Release build, 1920×1080 at scale 1, aarch64, 10 s sampling windows. Script: `dev/step5-measure.sh`;
raw output: `results/step5-measure-*/measure.txt`. "Wake-ups" are context switches of all the
process's threads per second (voluntary plus involuntary), read from `/proc`.

**Where.** All three columns were measured in the GPU development VM (Fedora 45, 6 vCPUs, 12 GiB, on an
Apple Silicon Mac), one run after the other, with nothing else running in the guest. The 1-minute load
average in the guest, printed by the script before each phase, was 0.3–1.7 (GPU), 0.5–1.2 (llvmpipe) and
0.8–1.3 (pixman), on 6 vCPUs. These replace the first round's numbers, which were taken in a shared
OrbStack machine at load 37–90 on 9 vCPUs (only their variants table below is kept from there). The VM is
quiet inside, but the Mac around it is not under our control: other work ran on the host at the same
time, and the GPU path, which goes to the host's GPU for every frame, is the most sensitive to that.
GPU-path figures for active work are given as the range of two runs (`step5-measure-gpu/`,
`step5-measure-gpu-run2/`); they are not representative of a native GPU (see below).

| Per desktop | OpenGL ES on the GPU (virgl) | OpenGL ES on llvmpipe | pixman |
| --- | --- | --- | --- |
| Rounded corners and shadows | Yes | Yes | No (animations only) |
| Idle CPU, empty desktop | **0.0%** | **0.0%** | **0.0%** |
| Idle wake-ups per second, empty desktop | **0** | **0** | **0** |
| Idle with GNOME Calculator open (after GTK's 10 s caret-blink timeout) | 0.0% CPU, 0 wake-ups, 0 frames | 0.0% CPU, 0 wake-ups, 0 frames | 0.0% CPU, 0 wake-ups, 0 frames |
| Threads | 2 | 14 (llvmpipe workers) | **1** |
| Compositor RSS / PSS, empty | 62 MB / 31 MB | 151–152 MB / 105 MB | **17.5 MB / 11.2 MB** |
| Compositor RSS / PSS with Calculator | 62 MB / 25 MB | 155–156 MB / 96–97 MB | 20.0 MB / 12.1 MB |
| 250×250 shm client at 60 fps (weston-simple-shm): compositor CPU, frames reached, wake-ups | 10–13%, 28–47 fps, 56–92/s | 37%, 52 fps, 1,437/s | **3.1%, 52 fps, 103/s** |
| Same, average time per drawn frame (of which buffer upload) | 2.5–16 ms (0.4–14 ms) | 0.8 ms (0.2 ms) | 0.2 ms (0.1 ms) |
| 1600×900 terminal scrolling continuously (`yes` in foot): compositor CPU, frames | 6–15%, 7–13 fps | 265% at 8 fps | **6.1% at 18 fps** |
| Same, average time per drawn frame (of which buffer upload) | 4–120 ms (3–37 ms) | 12 ms (11 ms) | 3.3 ms (0.05 ms) |
| Start to first frame, median of 5 (range) | 88–188 ms (81–279) | 116 ms (88–265) | **9 ms** (7–436) |
| Start to first frame showing a terminal spawned at start, median (range) | 139–473 ms (131–3,374) | 185 ms (144–419) | 66 ms (50–830) |

How to read it:

- **Idle is free on every path**, as in the first round: no frames, no timers, no wake-ups.
- **The GPU path's active numbers measure the VM, not a GPU.** Every frame goes to the host through
  virgl, and an shm client's buffer must be uploaded into a GL texture through the same channel: the
  upload alone took 0.4–14 ms per frame for a 250×250 buffer and 3–37 ms for 1600×900, and swung by up to
  10x between two runs minutes apart. The terminal stays slow on every path because foot redraws its
  whole window as fast as it can; the compositor's share is what to compare. A client that renders on
  the GPU itself and sends dmabufs (weston-simple-dmabuf-egl, vkcube, GTK4) avoids the upload: those ran
  at 50+ fps in `results/gpu-dmabuf-gpu/`.
- **pixman is still the cheapest software path** by a wide margin: 9x less memory than llvmpipe, one
  thread, 12x less CPU for the shm client and 40x less for the scrolling terminal, and it reached a
  higher frame rate on both. On this quiet machine llvmpipe keeps up at 60 fps for a small client (0.8 ms
  per frame) but needs 2.6 cores for 8 fps of a large scrolling window, nearly all of it in buffer upload
  (11 of 12 ms), which confirms the first round's suspicion that upload, not the effect shaders, is what
  makes llvmpipe expensive.
- **The GPU path is light on the CPU side**: 2 threads and 62 MB resident, of which about 31 MB
  proportional, against 151 MB for llvmpipe.
- **First frames:** pixman draws in under 10 ms; both OpenGL ES paths spend 80–280 ms setting up EGL.
  The first run of each series is the slowest (cold caches).

**The app's memory depends on the compositor's path.** GNOME Calculator is 122–124 MB RSS (61–64 MB PSS,
7 threads) when the compositor offers GPU dmabufs, but 234–235 MB RSS (151–161 MB PSS, 19 threads) when it
offers shm only (llvmpipe and pixman): GTK then renders in software inside the app, with its own thread
pool. On a GPU-less cloud host, every GTK app pays that. The desktop's own dbus-daemon is 4–6 MB.

Variants of the llvmpipe path, **from the first round** (contended OrbStack machine, so only the relative
differences mean anything; `results/step5-measure-llvmpipe-lp2/`, `-noeffects/`):

| llvmpipe variant | Threads | Compositor RSS | shm client CPU | scrolling terminal CPU / fps |
| --- | --- | --- | --- | --- |
| default (16 workers there) | 20 | 115–177 MB | 26% | 55–150% / 5–18 |
| `LP_NUM_THREADS=2` | 6 | 136–146 MB | 28% | 59% / 7 |
| effects off (`--no-effects`) | 20 | 122–132 MB | 19% | 60% / 14 |

So the effects shaders are not what makes llvmpipe expensive, and fewer llvmpipe threads save few
megabytes.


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
| 4 | linux-dmabuf can only be offered as v3 (no feedback) without a DRM main device, and there is no dmabuf allocator in the first test machine (no `/dev/dri`, no `/dev/udmabuf`). | Environment | **Resolved in the GPU VM:** on the GPU path the global is now v4 with default feedback naming the render node, and import works (gap 11, `results/gpu-dmabuf-gpu/`). |
| 5 | `Erroneous EGL call didn't set EGLError` warning at every llvmpipe start. | Smithay/Mesa, harmless | Ignored. |
| 6 | API churn since 0.7.0 (single `delegate_dispatch2!`, `with_committed_state`, new mandatory `XdgDecorationHandler::decoration_destroyed`, DnD handler split). Smithay's own examples on master are the only up-to-date reference. | Smithay (expected for a git dependency) | Followed `smallvil`/`anvil` at the pinned revision. Budget a day per Smithay bump. |
| 7 | `OutputDamageTracker::new(size, scale, ..)` must be given the output scale; I first passed 1.0 and fractional-scale output was garbled (wrong sizes, stale shadows). | Us | Fixed: `results/scale-1.5-llvmpipe/output.png` (after the fix) shows foot and Calculator at the right size, sharp, with rounded corners. The drop shadow at fractional scale was then still wrong (dark rectangles away from the windows). Cause: Smithay's `PixelShaderElement` passes the element's *logical* size as the shader's `size` uniform, so `v_coords * size` is logical, while the spike passed the shadow box, radius and sigma in physical pixels. **Fixed** by converting them to logical units; `results/scale-1.5-gpu/output.png` and `results/scale-1.5-llvmpipe/output.png` (rerun) show the shadow around the windows. |
| 8 | A client started for one compositor instance can connect to a later instance that reuses the same socket name (seen when an app started slowly under load and its compositor had already quit). | Us / design | Agent desktops must use unique socket names (and per-desktop runtime directories). Not implemented in the spike. |
| 9 | No cursor theme (the `--kms` backend draws a plain square), no keyboard repeat, US-layout-only text injection, no `xdg-activation`, `text-input-v3` or cursor-shape. | Spike scope | Not needed for the questions asked; Smithay has all of them. |
| 10 | Mesa's llvmpipe accepts a dmabuf it cannot map (Mesa prints `dmabuf import failed to mmap: Invalid argument`), and the compositor then dies with SIGSEGV in `lp_rast_shade_quads_mask_sample` when it samples it. Seen in the GPU VM: a GTK app, finding a GPU, sent virtio-gpu dmabufs to the llvmpipe compositor. | Mesa (llvmpipe) | linux-dmabuf is now offered only on the GPU path; the software paths offer shm only, as on a machine with no `/dev/dri` (where the cloud desktops run anyway). `SPIKE_SOFTWARE_DMABUF=1` restores the old behaviour. Worth a Mesa issue. |
| 11 | With linux-dmabuf v3 and no `wl_drm`, Mesa clients cannot tell which device the compositor uses (`MESA-EGL: warning: failed to get driver name for fd -1`). In the VM, EGL clients fell back to zink on Venus, and GTK4's default (Vulkan) renderer drew windows with no text or icons. | Us (protocol) | Fixed: v4 with default feedback naming the render node. GTK4, weston EGL clients and vkcube then render correctly and import without failure. |
| 12 | The VM's display shows every scan-out frame sRGB-encoded: host screenshots of `--kms` match the compositor's own read-back passed through the sRGB transfer function exactly (41 → 112, 36 → 105, 230 → 244), so dark colours look washed out. labwc shows the same (foot's background 36 appears as 105). | Environment (UTM display path) | Not ours; affects every compositor in the VM. Judge colours from the compositor's read-back, not from host screenshots. |
| 13 | systemd-logind deletes the user's runtime directory (`/run/user/<uid>`) when the user's last session ends, taking the Wayland and control sockets of a still-running compositor with it. Seen when a detached measurement outlived its SSH session. | Environment | `loginctl enable-linger` for the guest user. The gpu-vm provisioning should do this (see the report). |
| 14 | Each atomic commit on the VM's virtio-gpu takes 2–4 s at start (device reset 3 s, format test 4 s, first mode set 2 s): `--kms` takes about 11 s from start to the first frame on screen. Later flips complete at about 21 per second with an animating client (105 in 5 s), the rate the VM's display delivers; 0 when idle. | Environment (VM) | None needed for the spike. Frame pacing on real hardware is untested. |


## How much code

Rust in `src/` (written for the spike unless noted), counted with `wc -l` including comments:

| File | Lines |
| --- | --- |
| `src/render.rs` | 1,118 |
| `src/state.rs` | 803 |
| `src/control.rs` | 570 |
| `src/drm.rs` (DRM/KMS backend, follows anvil) | 352 |
| `src/main.rs` | 270 |
| `src/bin/spikectl.rs` | 143 |
| `src/effects.rs` (mostly GLSL) | 133 |
| `src/anim.rs` | 59 |
| **Total** | **3,448** |

Test harness in `dev/` (shell and Python): 786 lines.

The second round (GPU path fixes, dmabuf feedback, popup grabs, the two bug fixes and the DRM/KMS
backend) added about 550 lines, of which 352 are the KMS backend.

About 350 of those lines (protocol handler wiring and the input/focus pattern in `state.rs` and
`control.rs`), the popup grab, and the structure of `drm.rs` follow `smallvil` and `anvil` closely; the rest (renderer selection, the scene and damage
pipeline, effects, animations, read-back, control channel, single-app mode) is new. Smithay supplied all
protocol implementations, both renderers, the damage tracker, and `Space`/`PopupManager`/layer maps.
The shell scripts and Python helpers in `dev/` are test harness, not product code.
The first round, including the measurement harness, was written in one agent session; the second round (GPU VM) in another.


## The GPU path and the DRM/KMS backend

**Headless on the GPU** (`--renderer gpu`, or `auto` on a machine with `/dev/dri`) opens an EGL device
on the DRM render node and renders into an offscreen buffer exactly like llvmpipe. In the GPU VM it ran
first time on `OpenGL ES on virgl`; the effects shaders and the read-back needed no change. What did need
changing was dmabuf: with v3 and no feedback, Mesa clients could not find the compositor's device and GTK4
drew windows without text (gap 11). The global is now v4 with default feedback naming the render node.
The software paths no longer offer dmabuf at all (gap 10).

**On screen** (`--kms`, `src/drm.rs`, about 350 lines following anvil's udev backend, trimmed to one GPU
and one connector):

- a libseat session (seatd or logind) opens the primary GPU's card node;
- `DrmDevice`, a GBM device, an `EGLDisplay` on GBM and a `GlesRenderer`; the render node for dmabuf
  feedback comes from the same EGL device;
- the first connected connector with a free CRTC, in its preferred mode, becomes the compositor's one
  `Output`;
- a `DrmOutputManager`/`DrmOutput` (Smithay's `DrmCompositor`) takes the same `OutElem` list the
  headless path renders, plus two solid-colour elements for a square pointer; it picks planes and does
  the damage tracking itself;
- frames are driven by page flips: a repaint is queued only when nothing is pending, and the vblank
  event (`frame_submitted`) releases the next one, so an idle screen does no work;
- libinput through the session (`udev_assign_seat`) feeds keyboard, relative and absolute pointer
  motion, buttons with click-to-focus, and scroll into the same seat code as the control channel;
- session pause and resume (VT switch) stop and restart rendering.

The control channel keeps working in this mode: `info` reports the connector and flip count, and
`screenshot` re-renders the scene offscreen for a read-back.

Not done: more than one GPU or connector, hot-plug, mode changes, a hardware cursor plane and cursor
themes, presentation-time feedback, scan-out tranches in dmabuf feedback, keyboard repeat, and VT
switching keys. In the VM, start-up takes about 11 s because virtio-gpu's atomic commits are slow (gap 14),
and the display's colours are washed out by the VM (gap 12).

## Assessment

**The per-agent-process design works, and it is cheap when idle.** One binary, one process per agent
desktop, each with its own Wayland socket, control socket and session bus, gave clean isolation (the
single-instance app test shows why the separate bus is required, not optional). An idle agent desktop costs
nothing in CPU: zero frames, zero wake-ups, no timers, with or without an app open. A small change repaints
only its own pixels. The same process runs unchanged in a rootless, unprivileged container with no devices
and no network, driven from outside through a bind-mounted control socket. Smithay supplied every protocol
needed; about 2,900 lines of our own code got here, and nothing in Smithay blocked the design. A further
550 lines put the same scene and effects on a real display through DRM/KMS, with libinput.

**The cost of an agent desktop is the apps, not the compositor.** GNOME Calculator alone is 234 MB RSS when
it renders in software (about 123 MB when it can use a GPU); the compositor is 18 MB (pixman), 62 MB (GPU)
or about 150 MB (llvmpipe). Fleet planning should be done per app.

**Which renderer for agent desktops.** On a machine with a GPU, use the GPU (`--renderer auto` picks it
first): it carries the modern look, keeps the compositor at 2 threads and 62 MB, and halves the apps' memory
because they can render on the GPU too. Without a GPU, the evidence points to **pixman, not llvmpipe, as the default for
agent desktops**: about 9x less memory per desktop, one thread instead of 14, and 12–40x less CPU on the workloads
measured, confirmed on a quiet machine. llvmpipe
is the only software path with the modern look (rounded corners, shadows) and is pixel-identical without
effects, so it suits a human-visible session on a GPU-less machine, or a desktop someone is actively
watching. An agent mostly needs screenshots and input; it does not need shadows. The open/close animations
work on pixman too. If the owner wants the modern look on GPU-less agent desktops, the quiet-machine
numbers show where llvmpipe's cost is: buffer upload (11 of 12 ms per frame for a large window), not the
effect shaders. The alternative is corner masks and a nine-patch shadow on the pixman path, which needs a
small Smithay change (gap 2).

**Risks.** Tracking Smithay `master` means periodic API churn. The GPU path, dmabuf import and the KMS
backend were exercised only on a virtual GPU (virgl), whose frame times measure the VM, not real hardware;
GPU-path performance on real hardware is still unmeasured. Layer shell, popups and the clipboard were
exercised with one client each.

## Attribution and licensing

The protocol handler wiring in `src/state.rs` and parts of the input code follow Smithay's example
compositors `smallvil` and `anvil` (MIT, Copyright (c) 2017 Victor Berger and Smithay contributors).
The DRM/KMS backend in `src/drm.rs` and the popup grab in
`src/state.rs` follow anvil's udev backend and xdg-shell handler. Everything else was written for this spike. Dependencies are MIT or Apache-2.0 (Smithay and its
dependencies, serde, serde_json, png, base64, tracing, libc). No code was taken from niri or
cosmic-comp.
