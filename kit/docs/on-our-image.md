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
  packages are git crates, all from the one fork at one commit. A generator,
  `os/tools/cargo2-ref`, writes the source's list from kit's Cargo.lock without a network, as
  `bst source track` would. **Tried on a build machine** (`bst source fetch` and
  `source checkout`, 2026-12-18): `cargo2` as freedesktop-sdk pins it (plugins 2.5.0, the same
  code in 2.6.0) fails on our fork twice. It looks for a git crate only among the workspace's
  members, and the fork keeps the crates it patches (wgpu, naga, winit and four more) in
  `vendor/`, excluded from its workspace; cargo itself finds a crate anywhere in the repository.
  And it resolves `workspace = true` in a target's dependencies but not in a target's dev- or
  build-dependencies, which the fork's crates use. A local copy of the plugin with both fixed
  (`os/plugins/cargo2-tree/`, kind `cargo2_tree`) fetches and stages everything; the fixes belong
  upstream (buildstream-plugins-community) so that the copy can go. Fetching from cold takes about
  8 minutes, most of it the fork fetched once per git crate (34 times, about 12 s each).
- **kit/ is outside the BuildStream project.** A `local` source cannot reach outside `os/`, and
  `os/tools/bst` mounts only `os/`. For the first element the repository itself is a `git_repo`
  source at a pinned commit (simple, but every change to kit then needs that pin moved). The way
  for the product is the OS coordinator's call: the project's root at the repository's root
  (`element-path: os/elements`), so that `kit/` is a local source like `os/graphics-test`.
- **The Rust version.** freedesktop-sdk has Rust 1.100.0; kit pins 1.99.1 for the renderer. The
  element builds with 1.100.0 (it removes `rust-toolchain.toml`, which would otherwise ask rustup
  for 1.99.1). A newer compiler can warn where the older did not; whether it builds is the first
  thing the measurement shows.
- **Run-time libraries** are run-time dependencies of the element, not build ones: Wayland,
  xkbcommon and its data, glvnd, the Vulkan loader, fontconfig.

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

The measurement: the draft element `os/elements/kit/node-host.bst` (with
`os/include/kit-sources.yml` and `os/files/kit/build-measured`) builds the module and records,
from inside the sandbox, the lowest available memory and the highest resident size of any one
`rustc` with the crate it was compiling, and puts them in the artifact. Run once, on its own
branch, for one architecture (aarch64, on `ubuntu-24.04-arm`), by a one-job workflow that
restores freedesktop-sdk's artifacts from `main`'s cache entries (restore only, never save),
builds only this element, samples the runner's memory from outside too, and prints both. It does
not touch the OS workflows or their cache. Cost: one runner for about 60 to 90 minutes (fetching
about 470 crates and the fork, the dependencies from the cache, then the compile: on our build
machine the module builds in about 5 minutes with 6 cores and a warm dependency tree, so a cold
build on 4 cores is perhaps 20 to 30 minutes), within the free minutes.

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

## 5. The first run (to come)

The canvas built for the image, put in the test user's folder on a running TEST image in T209's
VM, started as a client of anvil in the user's session, with software rendering. What is measured
there: the canvas's own inspect interface answering from inside the VM, anvil's log, a picture
taken by the VM's own tools, time from start to first frame, frame time of a scrolling list and of
a window drag, memory.

The build environment: our build machines' Fedora 44 (glibc 2.43, older than the image's 2.44),
because the module links nothing but the C library, libm and libgcc_s, all of which the image
has in newer versions; Node's official build likewise needs only glibc 2.28 and libstdc++. For
this quick loop only: the element builds inside freedesktop-sdk's own sandbox.
