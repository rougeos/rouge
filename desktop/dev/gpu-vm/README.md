# GPU development VM

A Fedora aarch64 virtual machine on an Apple Silicon Mac, with a GPU-accelerated
virtual display, for compositor and UI toolkit experiments. It runs in UTM and
is driven entirely from these scripts. OrbStack, which the project uses for
builds, has no GPU and no display; this VM has both.

Status: working, verified on 2026-12-10 with UTM 5.0.9, macOS 27.2 on an M5,
Fedora 45 (kernel 7.2.11, Mesa 26.2.8). UTM calls its GPU acceleration
experimental, and the limits below are real.

## Quick start

```sh
desktop/dev/gpu-vm/create            # first time: a few minutes plus a 570 MB download, no prompts
desktop/dev/gpu-vm/start             # boot, wait for SSH
desktop/dev/gpu-vm/ssh               # shell in the guest
desktop/dev/gpu-vm/sync              # copy this checkout to ~/work/<name> in the guest
desktop/dev/gpu-vm/run -C '~/work/<name>' cargo build   # build there
desktop/dev/gpu-vm/compositor start sway   # a stand-in compositor on the display
desktop/dev/gpu-vm/screenshot        # PNG of the VM display, from the host
desktop/dev/gpu-vm/compositor stop
desktop/dev/gpu-vm/stop
```

The scripts work from any checkout or worktree of the repository. They all use
one VM, and keep all of its files in the main checkout's `build/vm/`.

| Script | What it does |
| --- | --- |
| `create [--force]` | Download and verify Fedora Cloud, generate the SSH key and cloud-init seed, write the UTM bundle, register it with UTM in place, set the shared folder, boot, provision. `--force` rebuilds the VM. |
| `start [--env NAME=VALUE ...]` | Start the VM (UTM opens its window) and wait for SSH. `--env` passes environment variables to QEMU and its render server for this start only (MoltenVK or virglrenderer debugging). |
| `stop [--force]` | Clean guest shutdown, forced after 60 s. |
| `ssh [command]` | SSH into the guest as `dev`, with the key under `build/vm/ssh/`. |
| `run [-C dir] command...` | Run a command in a login shell in the guest, from the shared repository at `/rouge`, or from `dir` (repository-relative, absolute, or `~/...`). One argument is run as shell code; several are run as a program and its arguments. Returns its exit status. |
| `sync [dir]` | Copy a checkout or worktree (default: the current one) to `~/work/<name>` on the guest's own disk with rsync, for builds. |
| `compositor start [sway\|weston\|labwc] [gles2\|vulkan\|pixman]`, `compositor stop`, `compositor status` | Run a stand-in Wayland compositor on the guest's DRM/KMS display. Later `ssh` and `run` sessions get `WAYLAND_DISPLAY` automatically. |
| `screenshot [file.png]` | Capture the VM's display from the host, through UTM's scripting `capture screen` command. Default output: `build/vm/screenshots/`. Its colours are wrong (see "The display path"); use `grim` in the guest to check colours. |
| `retina [on\|off]` | Turn UTM's Retina mode for the display on or off (the VM stopped), through UTM's scripting interface. `create` turns it on. |
| `provision` | Re-apply `guest-setup.sh` (packages and configuration) to a running guest. |

`guest-setup.sh`, `guest-compositor.sh` and `guest-bench.sh` run inside the
guest; the host scripts pipe them in over SSH.

Settings live in `lib.sh` and can be overridden with environment variables:
`ROUGE_VM_CPUS` (default 6), `ROUGE_VM_MEMORY_MIB` (12288), `ROUGE_VM_DISK_GIB`
(60), `ROUGE_VM_SSH_PORT` (52222), `ROUGE_VM_NAME` (`rouge-gpu`), `ROUGE_VM_DIR`.
CPU, memory and disk size apply when the VM is created; to change them later,
edit them in UTM's settings for the VM, or `create --force`.

## How it is built

**Control: UTM's scripting interface, with the bundle written by hand.** UTM is
a sandboxed app; its QEMU runs inside the app's XPC helper (`QEMULauncher`,
with a separate `QEMURenderServer` process doing the Vulkan and GL work), and
the display is drawn by the app itself over SPICE. There is no standalone QEMU
binary to run headless, and running the launcher by hand would lose the
accelerated display, so everything goes through the app:

- `utmctl` (`start`, `stop`, `status`, `ip-address`, `exec`, `file push/pull`)
  and AppleScript (`update registry` for the shared folder, `capture screen`
  for screenshots, `delete`) control the VM. No step needs a human: no
  permission prompt or first-run dialog appeared on this machine.
- AppleScript's `make new virtual machine` always creates the VM inside UTM's
  container under `~/Library/Containers/`. To keep the VM in the project
  folder, `create` writes the `.utm` bundle itself (`config.plist`, format
  version 4, plus `Data/`) under `build/vm/`, then opens it with
  `open -a UTM`. UTM registers a bundle opened from outside its own folder
  in place, through a security-scoped bookmark: QEMU's command line in
  `Data/debug.log` shows the disk, EFI variables and seed all read from
  `build/vm/`. Nothing is copied.

**Guest:** Fedora Cloud Base Generic 45 for aarch64 (qcow2, checksum-verified),
grown to 60 GiB, configured on first boot by a cloud-init NoCloud seed (an ISO
made with `hdiutil`, attached as a read-only USB CD). cloud-init creates the
user `dev` with the host user's uid (so the shared folder's files belong to
it), passwordless sudo, and the generated SSH key. `guest-setup.sh` then
installs Mesa (with the Venus Vulkan and virgl GL drivers), Vulkan tools and
validation layers, glmark2, vkmark, kmscube, sway, labwc, weston, foot, grim,
seatd, build tools and Rust (rustup, minimal profile). No desktop environment.

**VM:** QEMU `virt` machine with HVF (hardware virtualisation), UEFI, 6 cores,
12 GiB, virtio disk and network, display device `virtio-gpu-gl-pci`. With
UTM's default renderer (ANGLE on Metal) and default Vulkan driver (MoltenVK),
UTM adds `venus=true,blob=true,hostmem=8G` to the device. These two renderer
settings are app-wide preferences, not per VM; the defaults were left alone.

**Network:** QEMU user-mode networking. SSH is forwarded from
`127.0.0.1:52222` on the host to the guest's port 22 (localhost only).

**Shared folder:** UTM's VirtFS (9p, `security_model=mapped-xattr`) shares the
main checkout, mounted in the guest at `/rouge` through an fstab automount.

**The display and the text console:** Fedora 45's console on the VM display is
kmscon, a user-space console that holds DRM master on tty1, so a compositor
cannot take the display while it runs. `compositor start` stops kmscon and
starts the compositor through seatd, which gives the SSH user the DRM and
input devices without a logind seat session; `compositor stop` brings kmscon
back. A compositor the project builds itself must do the same (stop kmscon or
run under seatd/logind on the active VT).

## Verified capabilities

Everything here was measured on 2026-12-10 on this setup. Benchmarks ran at
1280x800 (the default VM display size) in the 6-core, 12 GiB guest. Raw logs
of the runs are kept under `build/vm/logs/` on the machine that ran them.

### The GPU in the guest

- `/dev/dri/card0` and `/dev/dri/renderD128` exist, driven by the kernel's
  `virtio_gpu` driver with `+virgl +resource_blob +host_visible +context_init`.
- **Vulkan: real, through Venus.** `vulkaninfo` lists `Virtio-GPU Venus
  (Apple M5)`, driver `venus` (Mesa 26.2.8), `apiVersion 1.4.334`,
  integrated GPU, 32 GiB heap, next to llvmpipe (lavapipe) as a second
  device. UTM advertises Vulkan 1.3; the guest driver reports 1.4. On the host
  the calls run on MoltenVK over Metal, in UTM's `QEMURenderServer` process.
  Present: geometry and tessellation shaders, multi-draw indirect, dynamic
  rendering, descriptor indexing, buffer device address, timeline semaphores,
  BC/ETC2/ASTC, `VK_EXT_external_memory_dma_buf`,
  `VK_EXT_image_drm_format_modifier`, `VK_KHR_swapchain`, present wait.
  Missing: `shaderFloat64`, `logicOp`, `VK_EXT_custom_border_color`,
  `VK_EXT_depth_clip_enable`.
- **OpenGL ES: real, through virgl, but only ES 3.0.** Mesa's default GL
  driver for the device is virgl (`GL_RENDERER: virgl`): OpenGL ES 3.0
  (GLSL ES 3.00) and desktop OpenGL 2.1 (compatibility profile only, no core
  profile). The host side runs on ANGLE over Metal, which caps it there.
- **Zink on Venus is not usable.** `MESA_LOADER_DRIVER_OVERRIDE=zink` reports
  OpenGL ES 3.1 and OpenGL 3.1 on Venus, with Mesa warning that the device
  lacks zink's base requirements, and glmark2 crashes on its first scene
  (abort offscreen, segfault on Wayland). MoltenVK fails to compile the Metal
  shaders zink generates (`program_source ... error: invalid operands to
  binary expression` in the QEMU log).

### Benchmarks

Accelerated against CPU rendering, same guest, same resolution:

| Benchmark | Accelerated | CPU (llvmpipe / lavapipe) |
| --- | --- | --- |
| glmark2-es2, offscreen (GBM, no compositor) | 393 (virgl) | 412 |
| glmark2-es2, fullscreen window in sway | 532 and 813 (two runs, virgl) | 36 |
| vkmark, headless | 406 (Venus) | 81 |
| vkmark, fullscreen window in sway | 42 to 58 (Venus, capped, see below) | not run |
| glmark2-es2 with zink on Venus | crashes | |

The totals hide the shape. Every frame through virgl or Venus costs a round
trip to the host of roughly 1 to 3 ms, so light scenes run at 300 to 900 fps
on either path and llvmpipe, on six M5 cores, wins some of them. Heavy scenes
are where the GPU shows (glmark2 offscreen, fps, virgl against llvmpipe):
terrain 100 against 2, refract 238 against 9, desktop blur 257 against 10,
shadow 543 against 90. On screen, llvmpipe falls to 36 because every frame
is then copied into the compositor; GPU-rendered frames are shared without a
copy.

Vulkan frames presented to a Wayland window are capped near 60 fps whatever
the present mode (immediate, mailbox or fifo all measured 57 to 60 on simple
scenes), so on-screen vkmark measures the cap, not the GPU. Headless Vulkan
is not capped.

Build speed, for scale: a release build of wgpu's `wgpu-info` and
`wgpu-examples` from clean took 10 min 45 s (47 min of CPU time) on the
guest's own disk.

### The display path

- A Wayland compositor started from SSH on the guest's DRM/KMS device, with
  seatd, shows in the UTM window and renders on the GPU:
  - **sway (wlroots) with its GLES2 renderer: works.** `GL renderer: virgl`.
    vkcube (Venus), es2gears and glmark2 (virgl) run in it, accelerated,
    tiled side by side.
  - **labwc with GLES2: works**, same clients, with window decorations.
  - **weston with its GL renderer: works**, same clients.
  - **sway with its Vulkan renderer: does not work.** Once it failed to create
    its Vulkan instance (`ERROR_OUT_OF_HOST_MEMORY`); when it starts, the
    screen stays black and screen capture fails (`grim: no supported format
    found`).
  - **weston with its Vulkan renderer: crashes at startup.** Venus aborts
    while importing the scanout buffer (`vkGetMemoryFdPropertiesKHR`, the
    guest driver gives up waiting for the host).
  - This matches UTM's own release note: "Linux desktop rendering in Vulkan
    does not work". A compositor here must render with OpenGL ES (virgl);
    Vulkan clients inside it are fine.
- **Screenshots from the host work** through UTM's AppleScript
  `capture screen` (`./screenshot`), with no screen-recording permission
  needed. They have the scanout's size and content, but not its colours:
  UTM applies the sRGB transfer a second time, so `#121212` comes out
  `#4b4b4b` and `#f0b100` comes out `#f8d900` (measured on 2026-12-15 against
  `grim` in the guest, which reads the exact values). Dark colours are the
  most affected. Whether the UTM window shows the same shift was not checked.
- **Retina mode and the window's size.** `create` turns on UTM's Retina mode
  (`NativeResolution`): one guest pixel per Mac pixel, so a compositor at
  scale 2 draws at the Mac's density; `./retina` changes it on an existing VM.
  The display starts at 1280x800 (UTM then shrinks the window to 640x400
  points). With dynamic resolution on, UTM sends the window's size in pixels
  whenever the window is resized or made full screen, but only through the
  SPICE agent channel, which opens only while a session agent is connected to
  `spice-vdagentd` in the guest. QEMU hands the size to virtio-gpu and the
  kernel makes it the connector's preferred mode (a `change` uevent on
  `card0`); a stand-in compositor does not switch to it by itself (sway keeps
  the modes it read at start). The canvas's scripts do both parts
  (`kit/apps/canvas/dev/guest-display.py`, described in the canvas README);
  verified: a 1280x800-point window gives 2560x1600, the 5K display's
  visible area 5120x2740.
- **Input devices:** QEMU's USB keyboard, mouse and tablet; while a SPICE
  session agent is connected, the pointer comes through the agent's own
  virtual tablet instead. Scrolling arrives as vertical wheel clicks only (no
  horizontal axis, no pixel-precise deltas, no pinch); the canvas README has
  the detail.

### SSH, commands and files

- SSH on `127.0.0.1:52222` with the key in `build/vm/ssh/`: works; `./ssh`,
  `./run` and `./compositor` are built on it.
- The QEMU guest agent works too: `utmctl exec rouge-gpu --cmd uname -a`,
  `utmctl file push` and `file pull`, and `utmctl ip-address` (the guest is
  `10.0.2.15` on QEMU's user network).

### The shared folder

The main checkout is mounted at `/rouge` over VirtFS (9p). It works, with the
right owner, but it is far too slow to build from:

| | Guest disk | `/rouge` (9p) |
| --- | --- | --- |
| Create small files | 4,100 per s | 34 per s |
| Read small files, cold cache | 12,000 per s | 35 per s |
| `stat` | 156,000 per s | 54,000 per s |
| Sequential write, then read | 249 MB/s, 306 MB/s | 80 MB/s, 122 MB/s |

So build on the guest's disk: `./sync` copies a checkout or worktree to
`~/work/<name>` in the guest with rsync over SSH (2.5 s for this repository;
later runs send only changes), then build there with `./run -C ~/work/<name>
cargo build`. Use `/rouge` to read a file or two, not to build.

### wgpu on Venus

wgpu (git main of 2026-12-10, version 31) sees three adapters: Venus
(Vulkan), llvmpipe (Vulkan) and virgl (GL). For Venus, `wgpu-info` reports
`WebGPU Compliant: true`, limits at WebGPU's or above (2D textures up to
32768, 1024 invocations per workgroup, 32 KiB workgroup storage, 2 GiB
storage buffers), and most native features, including `SUBGROUP`,
`SHADER_F16`, `SHADER_INT64`, `TIMESTAMP_QUERY` (also inside passes),
`TEXTURE_BINDING_ARRAY` with non-uniform indexing, `PIPELINE_CACHE`, BC, ETC2
and ASTC. Missing: `SHADER_F64`, `MULTI_DRAW_INDIRECT_COUNT`,
`CONSERVATIVE_RASTERIZATION`, `PIPELINE_STATISTICS_QUERY`, 64-bit atomics,
ray tracing, mesh shaders.

Running it is another matter:

- **Simple render pipelines draw correctly** in sway on Venus, with the
  Vulkan validation layers on and no validation error: `hello_triangle`,
  `cube` (screenshot checked). wgpu's image-comparison test for `cube` passes.
- **Every wgpu program aborts when it exits.** Even `cube`, after passing its
  image test, dies with SIGABRT while tearing down the device
  (`vn_DestroyCommandPool` or `vn_DestroyInstance` → `vn_ring_submit_locked`
  → `abort`). The host log shows why: a compute pipeline wgpu creates for
  itself failed to compile on the host (see next point), and destroying it
  is a command-stream error (`vkr: vkDestroyPipeline resulted in CS error`)
  that kills the context. Setting `WGPU_VALIDATION_INDIRECT_CALL=0` did not
  change this. Harmless for a quick visual check, fatal for anything that
  must shut down cleanly or run many devices.
- **Many shaders fail to compile on the host.** MoltenVK translates SPIR-V to
  Metal Shading Language, and the Metal compiler rejects the result for a
  large share of wgpu's (naga's) shaders. The QEMU log
  (`Data/debug.log`) shows the errors, most often `no matching conversion for
  functional-style cast from 'int' to '<struct>'` and `invalid operands to
  binary expression ('const constant uint *' ... and 'unsigned int')`. Venus
  creates pipelines asynchronously, so the guest application is not told:
  the pipeline silently does nothing (`boids`, a compute example, shows an
  empty window), and later commands that use it put the host context in error
  (`vkr: vkCmdBindPipeline resulted in CS error`), after which the guest
  driver aborts the process (`abort` in `vn_ring_submit_locked`; `shadow`
  died this way).
- **wgpu's own GPU test suite on Venus:** of the first 175 of 498 tests,
  155 aborted, 8 failed, 2 timed out and 17 passed, and nearly all the passes
  were tests skipped for a missing feature. The suite was stopped there. Most
  aborts are the exit abort above: all 18 image comparisons that ran before
  an abort had passed.

So, today, wgpu on this VM is good for simple rendering and for checking
that code runs on a real Vulkan driver, not for compute-heavy work: expect
Vello and other compute-based renderers to hit the same shader failures (see
below). wgpu's GL backend on virgl (OpenGL ES 3.0) is a second path, more
limited in features (no compute shaders in ES 3.0).

**Vello does not run on Venus.** Vello's `with_winit` example (git main of
2026-12-10, on wgpu 30) starts, then panics on its first frame: `In
Queue::write_buffer: Buffer with 'vello.scene' label is invalid`. During
that start the host failed to compile 34 of the 52 compute shaders it was
given (`no matching conversion for functional-style cast from 'int' to
'_8'`). Vello is all compute shaders, so it is the worst case for this
MoltenVK bug.

The common error looks like SPIRV-Cross's MSL output for a zero-initialised
struct. wgpu zero-initialises workgroup memory by default, so building
pipelines with that check turned off might avoid it; that is an untested
lead. The other ways forward are a newer MoltenVK in a later UTM, or UTM's
KosmicKrisp Vulkan driver (an app-wide UTM setting; UTM calls it incomplete
and recommends MoltenVK; not tried here).

### Stability

- **12 minutes under load, no fault:** sway with vkcube (Venus), es2gears and
  glmark2 `--run-forever` (virgl) tiled on screen, plus vkmark
  `--run-forever` headless on Venus. The display kept updating (a host
  screenshot every minute), the guest kernel logged no GPU error, SSH
  answered every minute. QEMU used about 115 % of one host core.
- **The 25-minute benchmark run** and over two hours of mixed use (builds,
  wgpu's test suite, compositor restarts) never hung or crashed the VM or
  UTM.
- **Process-level crashes, all in the guest and all recoverable:** zink on
  Venus, weston's Vulkan renderer, every wgpu program on exit, Vello (see
  above). Hundreds of aborted Venus clients during the wgpu tests did not
  take down the compositor or later clients. On the host, Vulkan contexts
  run in separate `QEMURenderServer` processes (several were visible at
  once during the tests).
- **Transient SSH failures under heavy guest load:** twice in three hours a
  connection failed (`Connection reset by peer`, `setsockopt SO_KEEPALIVE:
  Invalid argument`) while the guest ran 6-way builds and GPU tests at the
  same time; the next attempt worked. Scripts that must not fail should retry.
- **The QEMU debug log grows** by about 25 MB an hour with a compositor
  running (UTM logs every frame at debug level). `start` moves the previous
  session's log to `build/vm/logs/`; delete old ones as needed.
- **Display corruption:** none seen in any screenshot.

## Known limits

- **The VM stalls while the Mac's display is asleep.** With the display off,
  UTM's GL display path stops answering QEMU (the debug log fills with
  `spice: no gl-draw-done within one second`), the guest makes no progress,
  SSH times out and AppleScript calls to UTM time out (`-1712`). Observed
  during a boot: the guest booted only once the display came back on. The
  scripts run `caffeinate -u` (declare user activity, which turns the display
  on for the normal sleep delay; no setting changes) on `start`, while
  waiting for SSH, and before a screenshot. Long unattended runs need the
  display kept on, for example `caffeinate -d` running alongside, or a
  display-sleep setting the owner chooses. A locked screen was not tested.
- **Compositors must render with OpenGL ES (virgl), and only ES 3.0.** A
  Vulkan-rendered compositor does not work (sway black, weston crash), as UTM
  documents. A GLES 2 or 3.0 renderer, like Smithay's GLES renderer or
  wlroots', is what fits; anything needing ES 3.1 or 3.2 (compute shaders,
  some blur implementations) is not available.
- **Vulkan clients work only if their shaders survive MoltenVK.** Simple ones
  do; much of wgpu's and all of Vello's compute work does not, and the
  failure is silent until the process aborts. Check `Data/debug.log` for
  `mvk-error` when something draws nothing.
- **Vulkan presentation to a window is capped near 60 fps.**
- **Per-frame host round trips of 1 to 3 ms** make light rendering no faster
  than llvmpipe; the GPU wins on heavy scenes only.
- **The shared folder is too slow to build from**; use `./sync`.
- **One display.** No multi-monitor testing was done.
- **Fedora 45's kmscon console** owns the display until `compositor start`
  stops it.
- **UTM's GPU settings are app-wide** (Settings, Display: renderer backend
  and Vulkan driver). This VM relies on the defaults (ANGLE on Metal,
  MoltenVK). Changing them in UTM changes them for every VM.
- **UTM and its GPU stack change often** (four releases in two months, all
  touching graphics). Pin the UTM version when results matter, and re-run
  `guest-bench.sh` after an update.

## What lives outside the project folder

The VM itself, its disk, logs, key, seed, downloads and screenshots are all
under `build/vm/` (about 5 GB after setup; the disk image grows with use, up
to 60 GiB). Outside the project folder:

| Location | What | Size |
| --- | --- | --- |
| `/Applications/UTM.app` | UTM itself (installed beforehand with Homebrew) | 1.3 GB |
| `~/Library/Containers/com.utmapp.UTM/` | UTM's sandbox container, created on first launch: its preferences, including the VM list with a bookmark to the bundle in `build/vm/`; a cache of its firmware (`Data/Library/Caches/qemu/`, from which QEMU loads the UEFI code); its logs | Not measurable from a script: macOS refuses other apps access to an app's container (`du` gets "Operation not permitted"). The visible top level is 36 KB. The firmware cache holds at most the 316 MB `qemu` resource folder of the app. |
| `~/Library/Containers/com.utmapp.utmctl/` | `utmctl`'s own sandbox container, created on first use | Same restriction; 32 KB visible |
| `~/Library/Group Containers/WDNLXAD4W8.com.utmapp.UTM/` | UTM's app-group container (shared between UTM, its helper and `utmctl`) | Same restriction |

Nothing else: no change to `~/.ssh` (the scripts use `-F /dev/null` and their
own `known_hosts`), no system setting, no package installed on the Mac. QEMU's
GPU buffers use POSIX shared memory, which disappears when the VM stops. To
see the real container sizes, run `du -sh` on those folders from a terminal
that has Full Disk Access, or look at them in Finder.

## Recreating from nothing

1. Install UTM 5.0.9 or later (the project used Homebrew: `brew install --cask utm`).
2. Run `desktop/dev/gpu-vm/create`. It downloads the image (about 600 MB),
   creates everything under `build/vm/`, boots the VM and provisions it.
3. To start over: `desktop/dev/gpu-vm/create --force`. It deletes the VM
   (disk included) and builds a new one, reusing the downloaded image and
   the SSH key. Verified: 3 minutes from deletion to a provisioned guest with
   Venus, the share and sway working, with no prompt. A plain `stop` then
   `start` takes about 20 seconds to SSH.

To remove everything: `stop`, then
`osascript -e 'tell application "UTM" to delete virtual machine named "rouge-gpu"'`
(UTM unregisters the VM and deletes the bundle in `build/vm/` permanently, not
to the Trash; it fails if the bundle is already gone), delete `build/vm/`,
and remove what the list above names.
