# The canvas in the Linux guest

The canvas runs on Linux in the Linux guest in UTM on the Mac: our renderer, under a Wayland
compositor (sway), at the Mac's Retina density. This page says how to open it and what it can
and cannot tell about how Linux feels. Measured on 2026-12-18 (T186); the scripts are in
`kit/apps/canvas/dev/`, the details of the guest in `apps/canvas/README.md`.

## Open and stop

```sh
kit/apps/canvas/dev/open      # starts the guest if needed, copies kit/, builds, opens the canvas
kit/apps/canvas/dev/stop      # stops the canvas, and the guest if open started it
```

The canvas fills UTM's window; resize the window or make it full screen and the canvas follows.
Edits saved on the Mac reach it in about a third of a second. `D` switches light and dark;
Control with the wheel zooms.

- The first `open` after the renderer moves builds it in the guest: about 5 minutes (4 min 51 s on
  2026-12-18, 6.9 GB of the guest's 11.6 GB at the peak). Then about 40 s from a stopped guest,
  about 10 s when it is running.
- The painter: OpenGL by default. `--painter cpu` draws every page exactly as the build machines
  do, blur included, but too slowly for anything with a blurred material (below).
- If the checkout has moved since UTM last ran the guest, `open` says so: quit UTM and run it
  again.

## How fast it is

Medians, in the guest, at 5120×2820 pixels and scale 2, input written into the guest's own
pointer device (the path UTM's pointer and wheel take).

| | OpenGL (default) | CPU | Vulkan, patched (not available) |
| --- | --- | --- | --- |
| Scrolling the 10,000-row table | 57 to 59 fps | 47 to 56 fps | 58 fps |
| A wheel click to the first frame that moved | 26 ms | 32 to 37 ms | 24 ms |
| Dragging a window (Materials: the desktop's menu bar and dock) | 60 fps | 1 to 2 fps | 23 fps |
| The pointer's move to the frame with the window there | 14 ms | 0.5 to 1.2 s | 33 ms |
| The window opening animation, time between frames | 17 ms | 57 to 123 ms | 21 ms |
| Start, to the first frame | 3 to 8 s | 2.5 to 3 s | 2.3 s |
| Pictures the same as the build machines' | no: no blur | yes | yes |

- **OpenGL** keeps the display's pace on every page. It draws a blurred material (a window's
  chrome, the dock, a menu) as plain translucency: what is behind shows through sharp. The
  renderer skips the blur because the OpenGL surface cannot be copied from, and the same limit
  means the canvas cannot take a picture of itself there (agents use `--painter cpu` for pictures).
- **CPU** draws exactly what the build machines draw, to the pixel. Plain pages scroll at the
  display's pace, but every frame with a blurred material takes 0.1 to 1.2 s on five cores.
- **Vulkan** draws right and fast enough for plain pages, but the guest's Vulkan driver needs a
  change to the graphics library that is not on our renderer (`patches/rune/proposed/`); without it
  the canvas closes at its first frame. It was built and measured in the guest only.

## What is the same as on real Linux hardware

- Our renderer: layout, text (shaping and rasterizing: the pictures match the build machines'),
  the components, the motion. On the CPU painter, every pixel.
- Our scrolling after the input: the wheel step's animation, the list's physics, the scroll bars.
- The path through the system: a Wayland client under a compositor, the pointer and wheel from
  the kernel's input devices through libinput, frames paced by the compositor at 60 Hz, the
  compositor's confirmation that a frame was shown.
- The app on its own thread, hot reload, the canvas's controls.

## What is not

- **The trackpad.** It reaches the guest as a mouse: vertical wheel clicks of 15 points each, no
  horizontal scrolling, no pinch or swipe, and the Mac's momentum arrives as more clicks. So
  two-finger scrolling, the glide after the fingers lift, rubber-banding under the fingers and
  pinch zoom cannot be judged here. The canvas on the Mac (`dev/open-mac`) gets the trackpad's
  own events.
- **The graphics.** The guest's GPU is the Mac's, reached through UTM (OpenGL ES 3.0 and Vulkan
  translated to Metal), and every frame makes a round trip to the host. OpenGL has no blur;
  Vulkan needs the patch. What a frame costs on a real GPU, and what blur costs, are not measured
  here.
- **The display.** The compositor shows a 60 Hz virtual display; UTM then draws it in a Mac window,
  through the Mac's own compositor and refresh. The delays above end when the guest's compositor
  has the frame, not when the screen lights. Colors are right inside the guest; whether UTM's
  window shifts them was not checked.
- **The cursor, the keyboard and focus** go through UTM, not through our compositor or shell.

## What would be needed to judge the rest

- A Linux machine with a real GPU and a touchpad (a laptop, or a touchpad on the lab machine)
  running the canvas: finger scrolling and its glide, pinch, real frame costs, blur on the GPU.
- The renderer's Vulkan path on real hardware, which needs no patch.
- For delay to the screen itself, a camera on the screen, or a display that reports when each
  frame lit.
