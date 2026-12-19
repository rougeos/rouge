# rouge-compositor

Rouge's Wayland compositor, on [Smithay](https://github.com/Smithay/smithay). This is its first
stage (task T236): one output and the windows of our own apps, run as the session's one
compositor unit, `rouge-compositor.service` ([spec 34](../../specs/34-session.md) section 3).
The plan it follows is section 4 of [kit/docs/on-our-image.md](../../kit/docs/on-our-image.md);
the earlier proof it reuses is spec 02 section 10.1 (branches `spike/compositor` and
`spike/compositor-gpu`).

It is its own Cargo workspace with its own lock file. It is not a member of `kit/`'s workspace and
shares no build with the renderer.

## What it does

- **Two backends.**
  - The screen (the default) takes the seat from logind through libseat's logind backend (it sets
    `LIBSEAT_BACKEND=logind` itself when nothing else is set; there is no seatd). It finds the seat
    by the session's `XDG_SESSION_ID`, and opens no device itself.
  - It drives the first card with a connected connector, and the first connected connector on
    that card at its preferred mode.
  - Frames are driven by page flips. A frame is drawn only when something changed (a commit, the
    pointer, a window moved), so an idle desktop draws nothing and does not wake.
  - Input comes from libinput: keyboard, pointer and scroll. Key repeat is the client's job; the
    seat tells clients the delay and rate (600 ms, 25 a second). Ctrl+Alt+F1 to F12 switch virtual
    terminals through logind.
  - `--headless` is an output with no screen, drawn into a buffer of its own, paced at 60 Hz. It
    is for checks.
- **Drawing.** OpenGL ES through EGL on a GPU. When the only EGL device is a software one (a VM),
  or there is none, it draws with pixman (see "Software rendering" below); that is its own
  decision, from the device it is given, and the session passes no flag for it. On the screen,
  OpenGL ES draws into GBM buffers and pixman into dumb buffers (linear by definition: a plane
  that names no modifiers, as virtio-gpu's, makes GBM allocate with an implicit one, which pixman
  cannot map). linux-dmabuf (version 4, with default feedback naming the render node) is offered
  only on a GPU with a render node; on software paths clients get shared memory only, because the
  proof found Mesa crashing when dmabuf is offered on llvmpipe.
- **The hand-over from the start-up picture** ([spec 35](../../specs/35-early-picture.md)
  section 3). The DRM device is opened without resetting its connectors
  (`DrmDevice::new(fd, false)`). The connector keeps the CRTC already driving it. Nothing is
  committed before the first frame, which is drawn in full: today, the background colour. The
  pixel-identical first frame and the fade are a later stage.
- **Protocols**: compositor, subcompositor, shm, xdg-shell (toplevels, and popups with grabs),
  seat (keyboard, pointer), data device and primary selection, viewporter, fractional scale,
  presentation time, cursor-shape, xdg-decoration and layer-shell, plus xdg-output.
  - xdg-decoration always answers client-side: our apps draw their own chrome.
  - Presentation time reports the page flip's time from the kernel (vsync, hardware clock); on the
    headless output it reports the time the frame was drawn.
  - layer-shell is there because the next stage needs it.
- **Windows.** A new window is placed on its first commit with content. It is centred, never past
  the output's top or left edge, and later windows cascade from there. It is told the output's
  size as its bounds, gets the keyboard, and is raised and focused on click. A window moves and
  resizes by its own requests (xdg_toplevel's move and resize, from a press on its own title bar
  or edge). Maximize fills the output.
- **The pointer.** A plain built-in arrow (`src/cursor.rs`), drawn for every shape a client names
  through cursor-shape. A client's own cursor surface is drawn instead when it sets one. The image
  has no cursor theme; the vector cursors are task T106.
- **The session's side.**
  - When `NOTIFY_SOCKET` is set (a `Type=notify` unit), the compositor first listens on its socket.
    Then it runs `systemctl --user set-environment WAYLAND_DISPLAY=wayland-N`. Then it sends
    `READY=1`.
  - On SIGTERM (or SIGINT) it leaves its loop and exits 0, so `rouge-session stop` leaves the unit
    inactive, not failed; a crash or a kill still shows as a failure. Clients are disconnected,
    the seat is released, and the Wayland socket, its lock and the control socket are removed.
  - After a kill, `wayland-N` and its lock stay behind. At start the compositor says so in its log
    and takes the same name back, since no one holds the lock.
  - The unit's `ExecStopPost=` takes `WAYLAND_DISPLAY` out again.
  - It leaves, exiting 0 with its sockets removed, when logind removes its session or starts
    closing it (spec 34 section 3). The session is `XDG_SESSION_ID`, else the user's display
    session; the compositor watches logind's record of it in `/run/systemd/sessions` with inotify,
    as `sd_login_monitor` does.
  - When it cannot take the seat at start (no logind session, or libseat refused), it exits with
    status 69 (`EX_UNAVAILABLE`, shown by systemd as `UNAVAILABLE`) and says why. Any other failure
    exits 1, a bad command line 2.
- **The control socket** is a development and test tool, off unless `--control` is given. It is
  `$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY.control` (mode 0600), and its start is logged as a warning:
  while it is on, any process of the user can read the screen without the user seeing it, which
  a guarantee of the product forbids ([spec 15](../../specs/15-desktop-guarantees.md)). It will
  not be on in the product in this form: reading the screen there needs a broker that asks the
  user. It speaks JSON lines, one request and one answer a line, and only reads: nothing in this
  stage injects input or changes the desktop.

  | Request | Answer |
  | --- | --- |
  | `{"cmd":"info"}` | pid, Wayland socket, backend and renderer, output (name, size, refresh, scale), whether dmabuf is offered |
  | `{"cmd":"windows"}` | each window: id, title, app id, mapped, x, y, width, height, focused |
  | `{"cmd":"picture"}` | a header line `{"ok":true,"width":W,"height":H,"bytes":N}`, then the output as a PNG of N bytes; the client writes it where it wants |
  | `{"cmd":"frames"}` | the frame log: frames drawn since start, empty repaints, page flips, `ready_ms`, `first_frame_ms`, `first_flip_ms`, `first_window_ms`, `first_window_frame_ms`, and the last 64 frames as [ms since start, µs to draw] |

  On the screen, the picture is the scene drawn again in full with the screen's renderer into a
  buffer of its own. The screen's buffers belong to KMS. Headless, it is the buffer the frames
  are drawn into.

  A client that does not read cannot stop the desktop: nothing is written with the socket
  blocking. An answer is queued and sent as the client reads it, one request is answered a turn
  of the event loop, the next waits until the last answer is sent, and a client that reads
  nothing for 2 s while an answer waits is dropped.

## Security notes

What a client can and cannot do today:

- Every client that can open the Wayland socket gets every global. Nothing privileged is
  exposed: no screen capture (screencopy, image copy), no virtual keyboard or pointer, no input
  injection, no output management, no session lock.
- layer-shell is open to any client, so any client can put a surface above or below every window
  and take the keyboard while it is there. A later stage must restrict it to the shell's own
  processes.
- The keyboard goes to the focused window only, and the pointer to the surface under it. A
  client sees another's windows only through what the data device carries (the clipboard and
  drag and drop, which any client can read once it has the focus).
- The control socket (above) reads the screen and is off unless asked for.

## Not in it yet

A background scene; panels; effects (shadows, corners, animations); several outputs; hot-plug;
Xwayland; the session lock; screen capture protocols; input injection; the pointer path of T106;
the reserved action of T107; compositor-drawn frames of T120; the start-up picture as the first
frame; restricting layer-shell to the shell; a BuildStream element.

## Build

On Linux, with Rust 1.99.1 (`rust-toolchain.toml`) or newer and the development files of libseat, libinput, systemd
(libudev), libdrm, Mesa's GBM and EGL, libxkbcommon, pixman and wayland:

```sh
cd desktop/compositor
cargo build --release              # target/release/rouge-compositor
cargo build --release --examples   # and the check's client, target/release/examples/test-client
```

The binary links `libgbm`, `libseat`, `libudev`, `libinput`, `libpixman-1`, `libxkbcommon` and
glibc. It loads EGL and OpenGL ES at run time.

For our image, before there is an element, build on a machine whose libraries are no newer than
the image's: for aarch64, a Fedora 44 build machine (glibc 2.43; the image has 2.44). The newest
glibc symbol the binary uses is 2.39, and its newest libinput symbol is 1.19. Strip it before
copying it in (about 55 MB with line tables, 6 MB stripped).

## Run

In the session, as the unit's program (spec 34): no options. By hand on a VT, with a logind
session: `rouge-compositor`. Options:

```
--headless [--size WxH]           no screen (default 1280x800)
--scale F                         the output's scale (default 1)
--renderer auto|gles|pixman       default auto: EGL on a GPU, else pixman
--socket NAME                     the Wayland socket's name (default: the first free wayland-N)
--control                         turn the control socket on (development and tests only)
--control-path PATH               where (default $XDG_RUNTIME_DIR/$WAYLAND_DISPLAY.control)
--drm-device /dev/dri/cardN       the card (default: the first with a connected connector)
```

Logs go to stderr (the journal under systemd). The filter is `ROUGE_COMPOSITOR_LOG`, by default
`warn,rouge_compositor=info`. `ROUGE_COMPOSITOR_RENDERER=gles|pixman` overrides the renderer's
choice; it is for tests only (a drop-in's `Environment=`), and the session never sets it.

On the dev image, until the element exists (as root; `dev` is signed in):

```sh
# copy the stripped binary to /home/dev/user/rouge-compositor, then:
mkdir -p /run/systemd/user/rouge-compositor.service.d
cat > /run/systemd/user/rouge-compositor.service.d/50-ours.conf <<'EOF'
[Service]
NotifyAccess=main
EnvironmentFile=
ExecStart=
ExecStart=/home/dev/user/rouge-compositor --control
EOF
systemctl -M dev@ --user daemon-reload
rouge-session start dev
```

## Software rendering

With only a software EGL device the compositor draws with pixman, not OpenGL ES on llvmpipe.
Measured on the dev image in a VM (aarch64, virtio-gpu, 1280x800 at 75 Hz, the kit canvas app as
the client, drawing on the CPU; 120 wheel clicks 30 ms apart over its long list):

| | llvmpipe | pixman |
| --- | --- | --- |
| start to `READY=1` | 583 ms (213 ms on a restart) | 199 ms |
| start to first frame | 698 ms (the frame takes 115 ms) | 202 ms (3 ms) |
| memory (RSS) with the canvas | 160 MB | 51 MB |
| idle, 10 s | 0 frames, 0.0 % CPU | 0 frames, 0.0 % CPU |
| scrolling, 4.5 s | 148 frames, 12.9 % CPU, median 1.75 ms a frame | 142 frames, 2.4 % CPU, median 0.28 ms a frame |

The choice is made from the EGL device before any EGL context exists: a context on llvmpipe
holds about 70 MB that stay after it is dropped (measured: 121 MB with the canvas when the
context was made and dropped, 51 MB without it).

The scene of this stage (windows and a cursor, no effects) is copies of shared-memory buffers,
which pixman does directly, while llvmpipe runs a GL pipeline on the CPU for the same copies.
This is to be measured again when the compositor draws effects (shadows, blur), where pixman
may no longer be enough.

## Check

Without a screen, on any Linux build machine with Mesa (for llvmpipe):

```sh
cargo build --release --examples
python3 -I test/headless-check.py            # both renderers; --renderer pixman|gles for one
```

It starts the headless backend in a runtime folder of its own for each renderer. Then, through the
control socket only, it checks:

1. An idle compositor draws its first frame and then none for a second.
2. A small client's window is listed with its title, app id and size, and has the keyboard.
3. The picture holds the window's colour where the window is listed, and the background around
   it.
4. With the window open and idle, no frame is drawn.
5. The window goes with its client.
6. A control client that asks for pictures and reads nothing does not stop the desktop: another
   control client gets `frames` answered within half a second, an animated window keeps getting
   its frame callbacks, and the stalled client is dropped.
7. SIGTERM exits 0 and removes both sockets.

`.github/workflows/desktop.yml` runs the build, `cargo clippy -D warnings` and this check on
arm64 on pushes to `main` and `kit/` branches that touch this folder. The toolchain is
`rust-toolchain.toml`'s, the same as `kit/`'s.
