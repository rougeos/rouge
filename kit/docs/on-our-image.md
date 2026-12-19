# The desktop on our image: what it needs, and how it becomes elements

What the framework's apps, and a compositor of ours built on Smithay, need from our OS image;
each need checked against what the image carries; and the plan for building kit as BuildStream
elements. Task T074. Read on 2026-12-18 against `main` at a56978d3: the image as
`os/elements/rouge/system.bst` and `os/elements/oci/test/stack.bst` list it, and freedesktop-sdk
at the version `os/elements/freedesktop-sdk.bst` pins (26.08.6), read from its source at that
tag. Status: the list is a reference to be kept current while the desktop moves onto the image;
the element plan (section 3) is a proposal.

How a line was checked: **read** means read in the image's elements and freedesktop-sdk's at the
pin; **measured** means run on a build machine (Fedora 44, arm64); **to run** means it can be
settled only on a running image, and says how.

## 1. What the framework's apps need

An app today is a Node process, the native module `kit_node_host.node` (the core and the renderer,
in Rust) and the app's bundled JavaScript. The native module built on our build machines (Fedora
44, glibc 2.43) links only `libc.so.6`, `libm.so.6` and `libgcc_s.so.1`, and its newest symbol
version is `GLIBC_2.43` (measured with `objdump -p` and `-T` on a built module). Everything else it
opens at run time with `dlopen`, by these names (measured, from the module's strings):
`libwayland-client.so.0`, `libwayland-egl.so.1`, `libxkbcommon.so.0`, `libEGL.so.1`,
`libvulkan.so.1`, `libfontconfig.so.1`; and, only when there is no Wayland display, the X11 set
(`libX11`, `libX11-xcb`, `libxcb`, `libXcursor`, `libXi`, `libxkbcommon-x11`), which the
desktop never uses.

| Need | In the image? | Version at the pin | Gap and what fills it | Whose |
| --- | --- | --- | --- | --- |
| C library | yes (runtime-minimal) | glibc 2.44 | none: the module needs 2.43 or older, so one built on Fedora 44 also runs on the image | — |
| `libgcc_s`, `libstdc++`, `libatomic` | yes (runtime-minimal's gcc-libs) | GCC 16.2 | none | — |
| Wayland client, `libwayland-egl` | yes (`platform.bst`) | wayland 1.26.0 | none | — |
| xkbcommon and its keymaps | yes (`platform.bst`: libxkbcommon, xkeyboard-config) | 1.13.2; xkeyboard-config 2.49 | none | — |
| EGL (glvnd) and Mesa's OpenGL ES | yes (`vm/mesa-default.bst`, `platform.bst`'s libglvnd) | Mesa 26.2.8, glvnd 1.7.0 | none. Mesa is installed under `GL/default` with an `ld.so.conf.d` entry and its vendor files linked into the usual places | — |
| Vulkan loader | yes (`platform.bst`'s vulkan-icd-loader) | — | none | — |
| Software Vulkan (lavapipe) | yes: Mesa's `swrast` Vulkan driver on both architectures | Mesa 26.2.8 | none | — |
| Software OpenGL (llvmpipe, softpipe) | yes: in Mesa's gallium drivers on both architectures | Mesa 26.2.8 | none | — |
| An adapter for wgpu in a VM with no GPU | yes, seen | — | none. In the OS side's graphics test in T209's aarch64 VM (2026-12-18), a wgpu client found lavapipe on Vulkan (`llvmpipe`, type Cpu) and llvmpipe on OpenGL ES, at about 75 frames a second each; Mesa prints harmless `radv/amdgpu: failed to initialize device` lines while probing. The renderer asks for Vulkan only on Linux; with no hardware adapter it ranks software Vulkan above software OpenGL, and the software painter (`RUNE_CPU_FIRST=only`) needs no adapter at all. The renderer itself on the image is checked in the first run (section 5) | — |
| wgpu on Nvidia's driver | the TEST image carries Nvidia's driver on x86_64 | — | T129: wgpu on OpenGL found no adapter there. Vulkan on Nvidia is the renderer's default path; it is brick 7 of the OS plan and only matters on the lab desktop | os (T129) |
| fontconfig | yes (`platform.bst`) | 2.18.4 | none. Still needed: the interface and code fonts are our own files (`kit/fonts`, passed by `KIT_FONT_INTERFACE`, `KIT_FONT_CODE`), but text those fonts lack (emoji, CJK, Arabic, Hebrew) falls back to the system's fonts, which the renderer finds through fontconfig | — |
| Fallback fonts | partly: DejaVu, Liberation, GNU FreeFont, TeX Gyre, Carlito, Caladea, Noto Color Emoji | — | Noto Sans and Noto CJK are not in the image, though freedesktop-sdk has them (`components/noto-fonts.bst`, `noto-cjk.bst`). Our build machines' pictures use them, so CJK, Arabic and Hebrew would look different (or be missing) on the image until they are added, as dependencies of kit's element or in the image | kit decides, os adds |
| A cursor theme | **no**: freedesktop-sdk has none | — | A client asks the compositor for a shape (cursor-shape protocol) or loads an Xcursor theme; with neither, no pointer is drawn over our windows. anvil draws its own default. The set is the owner's pick (`kit/design/cursors.md`, T093; recommended: Adwaita 51.0 as our own copy), then an element of ours | kit (the set), os (the element in the image) |
| AT-SPI (accessibility) | yes (`platform.bst`'s at-spi2-core) | — | needs the user's session bus, which T208 brings | os (T208) |
| A session bus, `XDG_RUNTIME_DIR`, a Wayland socket the user may open | not yet for a user's session | — | T208 (today the test compositor runs as root and its socket is opened to the user by hand) | os (T208) |
| Node | **no**; freedesktop-sdk 26.08.6 has **no Node element** (it has `gyp-next` only) | kit needs 26.15.0 | An element of ours built from Node's pinned source (a prebuilt Node inside an element is not accepted, OS coordinator, 2026-12-18). Size and start below | kit writes it, os reviews |
| The web engine (CEF, for web views) | — | — | **Out of scope for now.** It is a prebuilt binary today (`crates/web-cef/fetch.sh`), which the image's rule does not accept; it needs its own plan | kit, later |
| A container runtime for the terminal app | yes: Podman is in the image | — | Not this task: the desktop's terminal will open in a rootless Podman container (T215, the OS plan's brick 7); a need of a later app | os (T215) |

### Node, measured

Node 26.15.0's official build for Linux arm64 (measured on a build machine, 2026-12-18):

- 235 MB unpacked; of that the `node` binary is 153 MB (31 MB compressed with xz), npm 17 MB,
  headers 65 MB. An app needs the binary only: no npm, no headers.
- It links `libstdc++`, `libatomic`, `libgcc_s`, `libm`, `libc` (newest symbol `GLIBC_2.28`), all
  in the image.
- `node -e 0` starts and exits in 10 to 20 ms with 51 to 55 MB resident.

A build of ours from source can be smaller: Node can use the image's ICU, OpenSSL, Brotli,
c-ares and SQLite instead of its own copies (`--shared-*`, `--with-intl=system-icu`; ICU's data
alone is about 30 MB of the binary). libuv, nghttp2, simdjson, simdutf and ada are not in
freedesktop-sdk and would stay bundled. What an app's start costs on the image (Node, then the
module, then the bundle, to the first frame) is measured in the first run (section 4).

Whether the product carries Node for the long run is the desktop's design question; this list
only says what it costs.

## 2. What a compositor of ours on Smithay needs

Read against Smithay as the TEST image's anvil element builds it (`os/elements/test/anvil.bst`,
Smithay at 82b88fd), which is the proven shape on the lab desktop and in the VM test.

| Need | In the image? | Gap and what fills it | Whose |
| --- | --- | --- | --- |
| libdrm, GBM, EGL, OpenGL ES | yes (`platform.bst`, `vm/mesa-default.bst`; `dummy-gbm` to link against) | none | — |
| libinput, libudev | libudev yes (systemd); libinput only in the TEST image, through anvil's element | none: our element lists freedesktop-sdk's `components/libinput.bst`, which then comes with it | — |
| libseat with logind | only in the TEST image, through anvil's element | our element lists `components/libseat.bst` (0.9.3). It also installs seatd's program and unit, which nothing may enable (logind is the only seat owner, T140): the same caveat as anvil's | os (that seatd stays disabled) |
| xkbcommon, xkeyboard-config | yes | none | — |
| pixman | yes | none; the software path the compositor proof used without a GPU | — |
| libdisplay-info | 0.4.0 in the image | Smithay's bindings accept only versions below 0.4: build with the feature off, as anvil is (the output's make and model then read "Unknown"), until the bindings accept 0.4 | kit |
| A software path in a VM | Mesa's llvmpipe (EGL) and pixman | stock anvil refuses a software EGL device; ours must allow it on purpose (as anvil's `ANVIL_ALLOW_SOFTWARE` patch does) or draw with pixman | kit |
| Xwayland | yes | not needed by our apps; for third-party X11 apps later | — |
| A cursor theme | no | as in section 1 | kit, os |
| Its place in the session | not yet | the named user unit T208 defines (`specs/34-session.md`, to come), in `session.slice` | os (T208) |

Mac hardware (its kernel, drivers, firmware and GPU) is another coordinator's, and nothing about it
is in this list.

## 3. Proposal: kit as BuildStream elements

### 3.1 The Rust side

`os/elements/test/anvil.bst` builds a Rust workspace with freedesktop-sdk's Rust
(`public-stacks/buildsystem-rust.bst`) and the `cargo2` source, which fetches every crate of a
Cargo.lock by its checksum and writes the `.cargo/config.toml` that makes `cargo build --frozen`
work with no network. What differs for kit:

- **The renderer is a git dependency.** anvil checks Smithay out with a `git_repo` source beside
  its workspace and uses it as a path dependency; kit's `Cargo.lock` names our renderer fork by
  URL and commit, for the renderer and for the seven crates kit patches from it. The `cargo2`
  source handles git crates (it checks each crate out at the pinned commit and writes the source
  replacement for the URL and `rev`), so kit's Cargo.lock is used as it is. 34 of the 473
  packages are git crates, all from the one fork at one commit. **Tried on a build machine** (`bst source fetch` and
  `source checkout`, 2026-12-18): `cargo2` as freedesktop-sdk pins it (plugins 2.5.0, the same
  code in 2.6.0) fails on our fork twice. It looks for a git crate only among the workspace's
  members, and the fork keeps the crates it patches (wgpu, naga, winit and four more) in
  `vendor/`, excluded from its workspace; cargo itself finds a crate anywhere in the repository.
  And it resolves `workspace = true` in a target's dependencies but not in a target's dev- or
  build-dependencies, which the fork's crates use. Both were confirmed by fixing them in a local
  copy, which then fetched and staged everything and let cargo resolve kit's workspace offline.
  That copy is gone: the plugin is LGPL and the repository is MIT, and copyleft files in our tree
  are the owner's call (D122). Fetching from cold took about 8 minutes, most of it the fork fetched
  once per git crate (34 times, about 12 s each).
- **How the crates get into the build instead.** First, as a step before `bst` (the OS
  coordinator's choice, 2026-12-18): a script ran `cargo vendor --locked` on kit into a gitignored
  folder under `os/`, which the element took as a plain `local` source (473 crates, 839 MB, 19 s
  on a hosted runner; the fork's `vendor/` folder did not trouble it). That replaced the copy of
  the plugin; the alternatives weighed were the two fixes sent upstream with a newer plugin pin
  (slow, not in our hands), a source plugin of our own under MIT, and the vendoring step. The
  plugin of our own came the same night (T221, `os/plugins/cargo-vendor.py`, documented in
  `os/docs/cargo-source.md`), and the element now uses it: its sources are our repository at a
  pinned commit and a `cargo-vendor` source with `manifest: kit/Cargo.toml`, which runs
  `cargo vendor --locked` at fetch time and pins the vendored tree by a digest. No step runs
  before `bst` any more. Track took 40 s and fetch 24 s on our build machine, 59 s on a hosted
  runner; the sandbox sees `.cargo-home/config.toml` and the 473 crates (805 MB) in
  `.cargo-home/vendor`, and cargo resolves kit's workspace offline from them alone.

### 3.2 The JavaScript side

The build sandbox has no network, and BuildStream has no npm source in the plugins our project
uses. Two ways:

1. **Bundle at build time** (recommended). An app is already built for production into one ESM
   file with React and our packages inside (`packages/cli/node/build.mjs`, esbuild). If that bundle
   is made before the element is built (in CI, or by a script whose result is committed for each
   release), the element only installs files: the bundle, the native module, the fonts. The image
   then needs no `node_modules`. The catch: esbuild itself and the style compiler run in Node with
   npm packages, so bundling *inside* the sandbox needs those packages there.
2. **npm packages as sources.** freedesktop-sdk builds no Node programs, so there is no precedent
   there. Each package of `package-lock.json` can be a `remote` or `tar` source pinned by its
   integrity hash (as flatpak-builder's npm generator does), with `npm ci --offline` in the build.
   140 entries in kit's lock today (16 of them not development-only), and native ones (esbuild's
   binary, the style compiler's) per architecture.
   Heavier, but everything is built from pinned sources inside the build.

The first is enough for the first element; whether the product's apps are bundled outside the
sandbox or inside it is a question for the OS coordinator (the image's rule is "every build input
pinned").

### 3.3 Node, the fonts and the licences

- **Node**: an element of ours from Node's source tarball, pinned by its SHA-256, built with
  freedesktop-sdk's Python and compiler, sharing the image's ICU, OpenSSL, Brotli, c-ares and
  SQLite. Its compile is long (V8; an hour or more on four cores is to be expected, to be
  measured) but needs a few GB, not 14. Built once per Node version and kept in our cache.
- **Fonts**: the three font files of `kit/fonts/files`, installed with the module and passed by the
  launcher as today.
- **Licences**: the fonts' texts are beside them; the renderer's `LICENSE` and the crates' licences
  need a step that collects them (`cargo about` or a script over the vendored crates); our own
  is the repository's `LICENSE` (MIT, D122), which the draft element installs.

### 3.4 The risk: memory, and how to measure it

Compiling the renderer's main crate takes about 14 GB (measured on our build machine); a standard
hosted runner has 16 GB, and BuildStream runs the build inside a sandbox on it with
`max-jobs` = the number of processors (4), so other crates compile beside it.

**Measured, 2026-12-19** (workflow `kit-element.yml` on the branch `base/kit-element`,
aarch64, `ubuntu-24.04-arm`: 4 processors, 15.6 GiB, 3 GiB of swap that stayed unused): it fits.

| Run | Crates from | Compile in the sandbox | Runner's lowest available memory |
| --- | --- | --- | --- |
| [50415043560](https://github.com/rougeos/rouge/actions/runs/50415043560) | the vendoring step | 9 min (573 s for `bst build`) | 6.4 GiB of 15.6 |
| [50417611676](https://github.com/rougeos/rouge/actions/runs/50417611676) | the `cargo-vendor` source | 14.5 min (891 s) | 6.4 GiB of 15.6 |

Both with 4 jobs (`max-jobs` = the processors), freedesktop-sdk's Rust (1.100) and kit's own
release profile. So the compile that takes about 14 GB on our build machines peaked at about
9 GiB here, the whole machine counted. Why the build machines' figure is higher is not measured
yet (their profile, a shared compile cache and other jobs beside it are candidates). The difference in compile time between the two runs
is not explained yet (same flags; runner variance is the likely cause). The sandbox's own record
(the peak `rustc` and its crate, and what the compile was set to: jobs, codegen units, debug info,
LTO, the rustc version) is written into the artifact, but neither run's workflow read it back (the
first checked out with integration, which needs a shell; the second wrote outside the folder the
container shares); the fix is ready, unpushed, for a third run if wanted.

The ways out below are therefore not needed today; they stay listed for when the renderer grows.

If it does not fit, in order of cost:

1. **Fewer jobs**: build the renderer's crate alone (`--jobs 1` once its dependencies are built),
   so nothing else competes; the variable `kit-jobs` sets it.
2. **More codegen units or a lower optimization for that crate only**: `codegen-units` 16 to 64,
   or `opt-level` 2 or `s` without thin LTO, through `CARGO_PROFILE_RELEASE_PACKAGE_RUNE_*`
   variables in the element; pictures and speed to be checked against the build machines'.
3. **A larger runner** (a paid one with 32 or 64 GB) for this element only.
4. **Link against a prebuilt artifact of ours**: build the renderer once outside the image build
   and take it in as a source. This breaks "built from source in the image build" and is listed
   only to say it was considered.
5. **Swap in the runner** (a swap file on its disk): makes the compile fit at the price of time.

## 4. Proposal: our own compositor's smallest variant (plan only)

What spec 02's proof (section 10.1; branches `spike/compositor` and `spike/compositor-gpu`, code in
`desktop/compositor-spike/` there) showed: a compositor on upstream Smithay, about 3,200 lines of
ours, headless and on a DRM/KMS screen (libseat, libinput, GBM), drawing with OpenGL ES on a GPU,
on llvmpipe or with pixman, hosting GTK clients, layer-shell panels and popups. What it left: it
ran under a seat daemon in a VM of its own, not in a logind session on our image; it is pinned
at Smithay 18f064c, which lacks the cursor-buffer fix the OS side took (82b88fd); its cursor was
Smithay's default; it was never an element; frame pacing on a real display, hot-plug and several
outputs were not shown.

The smallest variant that is worth an element:

- **One output.** The udev backend: the first connected connector at its preferred mode, frames
  driven by page flips; no hot-plug, no second output.
- **Seat through logind only**, by libseat's logind backend, started as the named user unit that
  T208 defines (in `session.slice`). It opens nothing itself (the OS side's rule).
- **Drawing.** OpenGL ES through EGL on a GPU; on a software EGL device (llvmpipe) on purpose,
  for VMs; pixman as the fallback if EGL is absent. dmabuf (with v4 feedback) offered only on a
  GPU, shared memory otherwise (the proof's Mesa crash on software paths).
- **The scene drawn by our renderer**, without putting the renderer inside the compositor: a
  small kit app as a layer-shell surface on the background layer (the renderer already supports
  layer-shell), so the compositor only composites. A first test scene can be a static entry of the
  canvas.
- **One client of ours**: the canvas (or the Tasks app) as an ordinary window.
- **Protocols**: xdg-shell, layer-shell, xdg-decoration (server side off: our apps draw their own
  chrome), viewporter, fractional scale, presentation time (the renderer's "shown on display"
  answer depends on it), cursor-shape, linux-dmabuf, seat, data device.
- **A control socket** for agents and checks (list windows, a picture of the output, the frame
  log), reduced from the proof's.

**The hand-over from the start-up picture** (`specs/35-early-picture.md` section 3, "Driver to
compositor"), and what each of its five asks needs in Smithay's DRM backend (read in Smithay at
82b88fd, `src/backend/drm`):

1. *Read the connector, CRTC and plane state before changing anything.* `DrmDevice::new(fd,
   disable_connectors)` takes the choice: `true` (what anvil passes) resets every CRTC at start,
   which blanks the screen; ours passes `false`, and the surface then starts from the state it read
   from the kernel.
2. *No mode set when the mode is already right.* `DrmCompositor` commits the first frame with
   `commit` (always `ALLOW_MODESET`) when the surface's pending state differs from the state it read,
   and with `page_flip` (no mode set) otherwise. So it holds if the pending state compares equal to
   the read one when the mode and connectors match. The state holds a mode property blob; whether a
   new blob for the same mode counts as a change is to be checked on hardware (if it does, a small
   change of ours: reuse the current blob when the mode is equal).
3. *Never a black or empty first commit.* Nothing in Smithay commits before the first frame when
   `disable_connectors` is `false`; ours must not call `reset_state` or clear the output before its
   first frame, and must render that frame fully before queuing it.
4. *The first frame is the same picture, pixel for pixel.* Ours: load the same file, draw it as a
   texture element at buffer scale 1, centred in physical pixels, on the same background colour,
   with no colour transform; then fade to the desktop.
5. *On Nvidia, start as soon as the card is ready.* Not in Smithay: when the compositor starts
   (the sign-in screen before any user's session) is the session's design (T208). The lab
   desktop's driver is the OS side's.

What it needs that anvil's element does not: our crate in kit's workspace (or its own) with
Smithay at the OS side's pin; the libdisplay-info feature off (or bindings that accept 0.4); a
cursor set as an element; the user unit and its environment from T208 instead of the root test
tool; Node and the kit element for the background scene. Started by the same `systemd-run` shape
the OS side proved, then by T208's unit.

## 5. First run, and the second under the session

**Record, 2026-12-18.** The canvas drew on our TEST image, as a client of the test compositor
(anvil), in a VM on an Apple Silicon Mac, with software rendering only. The VM: `os/tools/mac-vm`
(T209), the aarch64 TEST image of base run 50328970116, QEMU under HVF, 4 processors, 4 GiB,
`virtio-gpu-pci` without GL at 1280×800 (Mesa draws with llvmpipe and lavapipe). Everything was
copied in by hand; no image was built.

### The steps

On the Mac, from a checkout (paths under the main checkout's gitignored `build/`):

```sh
export MAC_VM_DIR=<main checkout>/build/mac-vm-kit MAC_VM_SSH_PORT=2291   # a VM of one's own
os/tools/mac-vm make 50328970116        # 20 min: download 5.4, seal 8.8, install 4.5
os/tools/mac-vm start                   # 31 s to SSH
```

The payload, built on a build machine (Fedora 44, arm64): the native module
(`kit/crates/node-host/build-addon.sh`, 146 s through the shared lock with the shared compile
cache), `npm ci` in a copy of `kit/` with Node 26.15.0, and Node's official binary: 369 MB.

In the VM, as root (`os/tools/mac-vm ssh ...`):

```sh
NEWPASSWORD=... rouge-accounts create kit --size 4G     # a user; its folders /home/kit/{apps,config,user}
PASSWORD=... rouge-accounts signin kit                   # opens the folders; starts no session
# the payload, piped in: tar -c payload | mac-vm ssh 'tar -x -C /home/kit/user/t074'; chown -R kit
rouge-test-graphics start --software                     # anvil, as root, on tty7, in its own logind session
systemctl start user@1000.service                        # BY HAND: the user's service manager
chmod 711 /run/user/0; chmod 777 /run/user/0/wayland-1   # BY HAND: anvil's socket opened to the user
```

Then the canvas, as the user, through its service manager (as `os/tests/flatpak-guest.py`'s
`as_user` does):

```sh
setpriv --reuid=1000 --regid=1000 --init-groups -- \
  env XDG_RUNTIME_DIR=/run/user/1000 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus HOME=/home/kit \
  systemd-run --user --unit=kit-canvas --collect \
  /home/kit/user/t074/run-canvas.sh app PAINTER /run/user/0/wayland-1
```

`run-canvas.sh` sets the painter, `WAYLAND_DISPLAY` to anvil's socket by its full path, and execs
`node packages/canvas/node/cli.mjs dev`. Input for the measurements went into the VM's own
virtual tablet through QEMU's QMP (`input-send-event`), never into the Mac. Frames were recorded
through the canvas's inspect interface (`lists` with `record`, as `tests/bench/blur_frames.mjs`
does); the pictures were taken by `os/tools/mac-vm shot` (QEMU's screendump).

The second run, on the dev image with the session (spec 34):

```sh
os/tools/mac-vm make 50425448809        # 14 min; the account dev is signed in at every start
os/tools/mac-vm start                   # 22 s to SSH
# the same payload, piped in as root to /home/dev/user/t074; chown -R dev
rouge-session start dev --software      # as root: dev's logind session and rouge-compositor.service
systemd-run -M dev@ --user --unit=kit-canvas --collect /home/dev/user/t074/run-canvas.sh app PAINTER
```

### By hand: what the session (T208) removed, and what is left

The second run (below) used the session of spec 34 on base run 50425448809. What the first run did
by hand, and where each stands now:

1. **The user's service manager**: removed. The dev image (`os/docs/dev-image.md`) makes the
   account `dev`, signs it in and starts its manager at every start, with root's SSH by key.
2. **The compositor as root, its socket opened to everyone**: removed. `rouge-session start dev`
   runs anvil as the user in a logind session on seat0, with its socket in the user's runtime folder.
3. **The environment by hand**: removed. A transient unit made with `systemd-run -M dev@ --user`
   got `WAYLAND_DISPLAY=wayland-1`, `XDG_RUNTIME_DIR=/run/user/1000`, `XDG_SESSION_TYPE=wayland`,
   `XDG_CURRENT_DESKTOP=Rouge`, the session's id, seat and terminal, the bus address and the
   folder's `XDG_*_HOME` from the manager; nothing was set.
4. **The portal's timeout**: removed. The frontend starts in about 60 ms, now that the user has an
   active graphical session. It has no backend yet: it offers GameMode, MemoryMonitor,
   NetworkMonitor, PowerProfileMonitor, ProxyResolver, Realtime and Trash, and a call to Settings or
   FileChooser fails at once with "No such interface" (no wait). The OS side's (spec 34 section 4).

Still by hand:

5. **`--software`** on `rouge-session start` in a VM without GL (the OS side's: a VM's choice of
   renderer, or anvil finding it alone).
6. **Where the app lives**: the payload copied into `/home/dev/user/t074` (ours: an element, or
   T210's quick loop).
7. **Window placement and size**: anvil puts the canvas's window where it likes, partly off the
   screen; it was dragged to the corner by its title bar for each measurement (ours, with our own
   compositor; anvil is a test compositor).

### What it showed

Pictures (under `build/t074/shots/` of the main checkout, not in the repository): the canvas at
start (`canvas-auto.png`), the Files prototype with 10,000 rows (`files-moved.png`), the materials
desktop with its blur, before and after a window was dragged (`materials-gpu.png`,
`materials-gpu-dragged.png`).

- **Health**: `kit-canvas health --live` from inside the VM: 162 entries from 37 files, every file
  loaded.
- **Text**: Inter and Fira Code from our own files, sharp and correctly shaped at scale 1.
  fontconfig's default sans is DejaVu Sans; no CJK or Arabic was looked at.
- **Blur**: the materials desktop draws its backdrop blur on the software Vulkan path (lavapipe).
- **Window placement**: anvil puts a new window at a place of its own (often the screen's centre),
  and the canvas's window, the size of the screen, then reaches past its edges. It was moved to the
  corner by its title bar each time. anvil also draws its own title bar (a green strip with two
  buttons), which our apps do not want (server-side decorations).
- **Cursor**: anvil's built-in fallback arrow ("Unable to load xcursor: Theme has no default
  cursor"); the image has no cursor theme.
- **Scale**: 1 (anvil's output at 1280×800); fractional scales were not tried with the canvas.

### Numbers

Each painter in a fresh canvas. "Scrolling": 120 wheel clicks 30 ms apart over the Files
prototype's table of 10,000 rows. "Drag": the Documents window of the materials desktop dragged
over the blurred wallpaper for 1.5 s. Frame rate and interval are of the frames the canvas drew
(intervals over 200 ms left out); the frame's cost is the canvas's update plus the renderer's encode,
medians. The output's rate is about 75 Hz (T209's clients drew at 72 to 75 frames a second).

| | Software painter (`RUNE_CPU_FIRST=only`) | Vulkan on lavapipe | OpenGL on llvmpipe |
| --- | --- | --- | --- |
| Start to first frame | 1.8 to 3.0 s | 2.7 to 4.5 s | 1.8 to 3.2 s |
| Scrolling, frames a second | 36 (interval 27 ms; cost 16 ms) | 17 (57 ms; 20 ms) | 12.5 (70 ms; 50 ms) |
| Drag on the materials desktop | 5 (encode 216 ms) | 7 (interval 143 ms) | 8 (encode 75 ms) |
| Memory of the canvas (resident) | 641 MB | 736 to 782 MB | 646 to 763 MB |

anvil itself: 147 to 163 MB resident. The machine: 1.1 GB of 3.8 GB in use with the canvas open.

**Second run, 2026-12-19**, under the session (base run 50425448809, the same payload, the same
method), one run each:

| | Software painter | Vulkan on lavapipe | OpenGL on llvmpipe |
| --- | --- | --- | --- |
| Start to first frame | 0.54 to 0.56 s | 1.9 s | 4.4 s |
| Scrolling, frames a second | 75 (interval 13 ms; cost 4.6 ms) | 63 (13 ms; 4.2 ms) | 30 (34 ms; 15 ms) |
| Drag on the materials desktop | 9 (encode 99 ms) | 14.5 (interval 68 ms) | 17 (encode 32 ms) |
| Memory of the canvas (resident) | 655 MB | 900 MB | 851 MB |

anvil: 152 to 160 MB. The machine: 1.2 GB of 3.8 GB in use. `health` from inside: 162 entries from
37 files, every file loaded, as before.

The second run is about twice as fast, and the session is not why: in the same VM, at the same
time, the first run's way (anvil as root from `rouge-test-graphics`, its socket opened by hand) gave
62 frames a second on the software painter's scroll, against 75 under the session. The canvas's own
update time fell from 11.5 ms to 3.4 ms a frame, which no compositor changes; the Mac (which runs
the VM beside other work) was presumably busier during the first run, which was not measured. Read
the two tables as two samples of a noisy machine, not as a gain.

How much to trust them: single runs, 4 virtual processors shared with anvil drawing on llvmpipe,
input at 33 clicks a second, so the scroll's rate is also bounded by the input's. The first run with
the default painter took 1.2 s to its first frame, a later one 3.2 s, and one start 30 s (while
another canvas was still exiting): start times vary a lot here. The software painter is the only one
fast enough for plain pages; nothing is fast enough for the blurred materials without a GPU, as in
the UTM guest (`linux-vm.md`). The Vulkan and OpenGL figures for a plain page are below the
software painter's, so the renderer's GPU paths on a software driver cost more than its own
software painter.

### The session from the client's side (second run)

- **The compositor killed** (`SIGKILL` to anvil): the canvas ended at once and cleanly, "the display
  connection failed: Broken pipe", exit status 1; it does not reconnect. The unit restarted anvil
  1.4 s later on the same socket name, and a new canvas started on it normally (first frame in
  0.56 s). `graphical-session.target` was stopped and reached again 2 ms later, while no compositor
  ran; the portal and the accessibility bus, which hang off it, were stopped and not started again.
- **`rouge-session stop dev`**: 0.15 s; the canvas ended as above; the logind session was gone and
  `WAYLAND_DISPLAY`, `XDG_SESSION_ID` and `XDG_CURRENT_DESKTOP` were out of the manager's
  environment. Left: the user's manager with its bus, PipeWire, WirePlumber, PipeWire's Pulse
  server and mpris-proxy (it is lingering, by design of the dev image), and in `/run/user/1000` the
  dead `wayland-1` socket and its lock. The compositor's unit ended `failed`: anvil's exit on
  `SIGTERM` (status 143) is taken as a failure.

### Errors and warnings

- The canvas, each start with a GPU painter: Mesa's probe of the AMD virtio driver prints
  `MESA: error: vdrm_device_connect failed` and `radv/amdgpu: failed to initialize device`, eight
  times, and `MESA-EGL: warning: egl: failed to create dri2 screen` twice. Harmless; noise in every
  app's log until the image or the app stops probing that driver.
- The canvas: React's `Each child in a list should have a unique "key" prop`, from
  `WindowFrame`, printed 60 ms after the Files prototype (`apps/prototypes/files/files.canvas.tsx`)
  was opened, and at each later start (which reopens it); not with the type specimen. A fault of
  ours, to fix in kit.
- The portal's timeout (first run only).
- anvil as the user (second run): `Unable to become drm master, assuming unprivileged mode`;
  it still drives the screen and input through logind.
- anvil: `Preferred format AB24 / AR30 / AB30 not available`, `Erroneous EGL call didn't set
  EGLError`, `Failed to destroy old mode property blob`, the cursor theme; all seen in the OS side's
  own runs too.

### Third run: the desktop's background under our compositor (2026-12-19, T242)

Base run 50457118931's TEST image (our compositor at `/usr/libexec/rouge-compositor`), the same VM
method, a payload of the native module (the workflow's `kit-bin-ARM64`), `kit/` with `npm ci`, and
Node's binary in `/home/dev/user/t242`. The compositor was started by hand with a drop-in to its
unit: `ExecStart=/usr/libexec/rouge-compositor --control --shell "<payload>/run.sh background"`,
where `run.sh background` runs `kit-react start` in `apps/shell-background`. Then
`rouge-session start dev`, and the canvas as a window (`systemd-run -M dev@ --user`, `--size 960x600`).

- The compositor: ready in 295 ms, pixman (software EGL device), 1280x800 at 75 Hz; the shell
  process started 2 ms after ready.
- The background: shown 829 ms after the compositor's ready (show asked +95 ms, the surface made
  +311 ms, its first frame presented +829 ms); drawn with Vulkan on llvmpipe, not the CPU painter;
  291 MB resident (peak 318 MB); idle for 10 s, 20 ms of CPU and no frame drawn by the compositor.
- Killed (`SIGKILL`): the compositor logged the end and started it again 100 ms later; shown again
  271 ms after the kill; the canvas's window kept its id and its place.
- `rouge-session stop dev`: 293 ms; no compositor, shell process or Node left; no Wayland socket, lock
  or control socket in the runtime folder; the compositor's unit inactive with result success. The
  canvas ended with status 1 on the lost connection, as before. The background runs in the
  compositor's unit's cgroup, so the unit's memory peak (412.8 MB) includes it.
- Pictures (under `build/t242/shots/` of the main checkout): the background alone, the canvas over
  it, and the screen after the kill.

### What is not done

The canvas at scale 2 or 1.5; the Tasks app; delay from input to
frame (the `drags` record holds none for a window moved this way); a run on real hardware with a GPU.
