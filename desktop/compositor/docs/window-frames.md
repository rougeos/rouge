# Window frames, and a way to handle a window that never depends on its app

Design for task T120 (D93; open question Q211). Stages 1, 2 (i), (ii) and 3 are built (sections below). It serves D86 (no single
app, and no single piece of the desktop, can take the desktop down), D84 (the way back always
works), D80 and D63 (the look is ours, classic macOS behavior), and spec 15's "the compositor can
always draw its own frame".

## What is there today, and the facts this rests on

- **The compositor** answers `xdg-decoration` with client side for every window, and moves and
  resizes a window only when its app asks (`xdg_toplevel.move`/`resize` start our own `MoveGrab`
  and `ResizeGrab`, `src/grabs.rs`). It sends no ping. It draws with Smithay's GLES renderer, or
  with pixman when the only EGL device is a software one.
- **The decoration protocol** (`xdg-decoration-unstable-v1`): the client may ask for a mode; "the
  compositor can decide not to use the client's mode and enforce a different mode", and "the
  specified mode must be obeyed by the client". But it covers only a client that creates a
  decoration object for its window. A client that never binds the protocol draws its own frame,
  and nothing can make it stop.
- **GTK** (public reports and merge requests; not tried here): it draws its own frame by default
  and negotiates through a decoration protocol only where the compositor prefers server side, and
  an app with a header bar keeps it. GTK 3 speaks KDE's older decoration protocol; its move to
  `xdg-decoration` was still a work in progress in the merge requests I could read. Qt, Chromium,
  most games and X11 apps accept a server-drawn frame. GNOME's compositor draws client-side frames
  only. **To be measured in stage 3** with real apps from the catalog, not taken from reports.
- **A hung client.** `xdg_wm_base.ping`/`pong` is the protocol's only "are you there". Smithay
  gives `ShellClient::send_ping` (one ping at a time per client) and `XdgShellHandler::client_pong`;
  the timer and the verdict are ours. GNOME pings a window when it is used or asked to close, and
  shows "not responding" after 5 s with no answer (`check-alive-timeout`, default 5000 ms; its bug
  reports show games and slow loads tripping it, and people raising it to 15 s).
- **Our look** exists only in the framework's renderer (Rune under `kit/`: text through Parley,
  continuous-curvature corners, the soft shadow). It draws offscreen too (the inspect snapshot).
  The background, a kit app run as a shell process, measured on our image (T242): 291 MB
  resident, shown 829 ms after the compositor was ready, drawn with Vulkan (llvmpipe in a VM).
- **The renderer's build** needs about 14 GB for its main crate, one compile at a time across all
  agents; the compositor is kept in its own workspace precisely so that it shares no build with it.
- **Our own apps already say where their bar is** (D96, `kit/docs/protocol.md`, "The window's
  title bar"): `titleBar: "hidden"`, `movesWindow` nodes and a `windowControls` place. On macOS the
  system then draws the three buttons at that place and moves the window from those nodes. The
  same split works for us: the compositor draws the buttons and does the moving.

## 1. Who draws a frame, and with what

| | (a) the compositor, own drawing | (b) a shell process draws each frame live | (c) the renderer linked into the compositor | **(d) a painter makes the pictures; the compositor lays them out** |
| --- | --- | --- | --- | --- |
| How | Textured rectangles, a text rasterizer and corner/shadow shaders of the compositor's own | A kit shell process draws every window's bar and edges as surfaces the compositor attaches to the window, at every size | The compositor calls the framework's renderer to draw frames in its own process | A kit shell process (the *painter*) renders the frame's **pieces** offscreen: the bar's ends and middle, the three buttons in each state, each window's title text, the shadow as a nine-slice, the corner mask. The compositor stretches, places and hit-tests them, and does move, resize and close itself |
| Look | An approximation: a second text stack, second corners, second shadow; drifts from the apps' own bars | Ours, exact | Ours, exact | Ours, exact: every pixel comes from our renderer, the pieces are stretched only along flat runs |
| Code | Large in the compositor (text shaping, hinting, fallback fonts) | Large: per-window surfaces kept in step with each window | Small glue, but the renderer's whole build in the compositor's | Medium: a shell-only protocol (pieces asked and handed over as buffers), a painter app, a layout in the compositor |
| Memory | Small | ~300 MB process, plus a bar-sized buffer per window and state | The renderer in the compositor (Vulkan and GLES in one process) | ~300 MB process (less if written against the Rust interface without Node: to measure); per window, one title picture (about 180 KB for a 400 by 28 point title at scale 2); shared pieces under 1 MB |
| A frame while resizing | Same frame | One round trip per size: the bar lags the content, or the compositor waits for two processes | Same frame | Same frame: nothing is redrawn but the title, which does not change on a resize |
| Start | None | ~0.8 s before the first frame can be drawn | Renderer start in the compositor's start | ~0.8 s for the painter; meanwhile a frame with the bar's shape and buttons but no title (pieces kept from the last session in the runtime folder would avoid even that: to decide in stage 2) |
| The drawing piece dies | The compositor | Frames vanish until restart; windows stay movable only if the compositor kept hit-testing | **The compositor, and the whole desktop with it** (a panic or a stall of the renderer, D86) | Nothing visible: the compositor keeps the pieces it has; only new titles wait for the restart (three tries in 60 s, as every piece) |
| Client-drawn windows' shadow and corners | Same shaders | Separate | Same | Same pieces (section 5) |

**Recommendation: (d).** It is the only one that is both exact (D80: pixels from our own renderer,
the same code that draws the apps' own bars) and safe (D86: a painter that dies costs a title's
update, never a window; the compositor never waits on it, and the renderer never runs in the
compositor). (c) is ruled out by D86 and by the build; (a) by D80; (b) costs a round trip on every
resize step and still needs (d)'s fallback. The painter is a shell process like the background,
started from its declaration (T253), on a private global offered to shell processes only. It
learns every window's title, which it needs and which a shell process may know.

## 2. The four cases

- **An app that accepts our frame** (binds `xdg-decoration`, any mode or none asked): we answer
  **server side**. The compositor puts the painter's bar above the window's geometry, the shadow
  around it, clips the content's corners with the mask, and handles the bar itself: a press drags,
  a double press does what the classic Mac does (zoom), the buttons close, minimize and zoom. The
  app's title (`xdg_toplevel.set_title`) goes to the painter.
  (KDE's older protocol leaves a gap here: an app that makes its object and asks for nothing is told
  that server side is the default, and gets no frame. No app was seen to do that, T1680.)
- **An app that draws its own frame** (never binds, or a GTK header bar app that keeps it; our own
  apps through section 4): we draw nothing around it, apart from the shadow and the corners of a
  window that declared them (section 5). It moves when it asks, and always by section 3's ways.
- **An app that has stopped answering.** The compositor pings a client when the person acts on one
  of its windows (a press, a key to it, a close), at most once a second, and on a timer every 5 s
  while a window of it is shown. No pong within **3 s** of an action: the client is *not
  answering*. The pointer over its windows becomes the busy pointer (ours: it never asks the app).
  A window whose app draws its own frame gets **a strip of ours over its top edge**: the bar's
  ends, the buttons and the title, as for a server-drawn frame. The person can move, resize,
  minimize and close it from there and from section 3's ways. Closing a not-answering window
  offers *Force Quit* (who kills, and how, is the OS coordinator's matter for D84 and D86; the
  compositor knows the client's process from its socket's credentials). A pong takes it all away.
- **An X11 app, through Xwayland later.** The design must leave room for: windows that are not
  `xdg_toplevel`s (so the frame code works on our own window type, not on the protocol's), the
  X11 decoration hints (`_MOTIF_WM_HINTS`: most X11 apps take a server frame), and `_NET_WM_PING`
  as a second source of "not answering". Nothing else changes.

## 3. The way that never depends on the app

| Way | What it needs | Buildable now? | Recommendation |
| --- | --- | --- | --- |
| **Control and Command held while dragging anywhere in a window moves it; near an edge (8 points), resizes from that edge** | The compositor checks the modifiers on a press before the client sees it, then starts the `MoveGrab`/`ResizeGrab` it already has | **Yes**: the grabs and the input path are in the tree | Yes, first. The same keys as macOS's own (Control-Command-drag), so no app's Command-click is taken |
| **The strip over a not-answering window** (section 2) | Ping and pong, the painter's pieces (or a plain fallback until there is a painter) | Ping and the hit-testing yes; the look with stage 2 | Yes |
| **Commands from the dock and the window overview** (close, minimize, move to front) | A shell protocol: the list of windows and commands on them, offered to shell processes only | The protocol yes; there is no dock or overview yet | Yes, when they exist |
| **A key for close that goes to the compositor first** | A key the compositor keeps | Yes | **No** as a separate close key: on the Mac, Command-W is the app's (it may ask to save). The compositor keeps one key instead, beside D84's reserved action: Command-Option-Escape, *Force Quit*, as on the Mac, which needs no answer from the app |

**Since D202 (2026-12-21)** the first two rows are replaced: there is no key chord for moving a
window (the Control-Command drag went with T107; the checks' own press stands for it, in the
README's developer notes), and a window whose app is not answering is darkened with a spinner and
moves from anywhere in it ("A window whose app is not answering", below) rather than getting a
strip. The window shade below was not built: minimize goes to the dock since T2390, and is drawn disabled and
takes no press while none is there.

**Minimize until there is a dock:** *window shade*, as Mac OS 8 and 9 did: the window collapses to
its bar (ours, or for a client-drawn window, the strip of its bar's height) and stays where it was;
the minimize button or a double press on the bar opens it again. Nothing can be lost, and nothing
waits on a dock. When the dock exists, minimize sends the window there (owner's question 3).

## 4. Our own apps' windows

A kit app that hides the platform's bar (D96) tells the compositor three things, on a small
private protocol of ours (`rouge_window_shape_v1`) offered to **every** client, since it only
describes the client's own window and gives no power:

- `set_drag_region(wl_region)`: where a press moves the window (the `movesWindow` nodes minus
  their controls and fields), in surface coordinates;
- `set_controls(x, y)`: where the compositor puts **its** three buttons (the `windowControls`
  place: start edge and center line);
- `set_corner_radius(r)` (section 5).

All three are double-buffered and applied with the surface's commit, so they never disagree with
what is drawn. The compositor starts the move on the press itself, with no round trip, and draws
the buttons above the app's content, with the painter's pictures: they look like a server frame's,
and they work when the app hangs. No existing protocol does this (`xdg-shell` has only the app's
`move` and `resize` requests; nothing standard declares a draggable region). The framework's
interface does not change: `titleBar: "hidden"`, `movesWindow` and `windowControls` (and their
Rust twins) are already the interface; on our OS the backend sends them through this protocol
instead of doing nothing.

## 5. Shadows and corners of client-drawn windows

- **Who draws them:** the compositor, from the painter's shadow nine-slice and corner mask, for a
  server-framed window, for a window that declared a corner radius (our own apps), and for a window
  that draws its own frame (T2535). Our apps draw neither (kit's `WindowFrame` with `isAppWindow`
  already draws no edge and no shadow).
- **How it learns the bounds:** `xdg_surface.set_window_geometry`, which says where the visible
  window is inside the surface; the shadow is laid around that rectangle, and the corners of the
  content inside it are clipped with the mask.
- **The radius:** `set_corner_radius` (section 4). A window that declares none and draws its own
  frame has the radius of a window we frame (T2535): its client says so through either decoration
  protocol, or it draws outside its geometry. What it draws outside its geometry is not drawn, so
  its own shadow does not double ours; a press there still reaches it, where such apps keep their
  resize edges. Not maximized or fullscreen. A window that neither says it nor draws outside its
  geometry (a game, a picture viewer) stays as it draws: nothing says it has a frame to round.
- **Renderers:** GLES draws the mask with a custom texture shader (Smithay has
  `compile_custom_texture_shader` at our pin). Smithay's pixman renderer uses a mask only for
  opacity: a clip by a picture there needs an element of our own, or a change in Smithay
  (spec 02 already notes the same). A shadow is only an alpha picture, which both can draw. The
  pixman path is stage 2's first measurement.

## 6. Stages

1. **No look, only the guarantees** (small, buildable now): ping and pong with the timing above,
   the not-answering state on the control socket; Control-Command-drag to move and near an edge to
   resize; window shade on a control command. Headless checks: a client that stops answering
   is marked within 3 s and unmarked on its pong; a modifier drag moves a window whose app never
   reads its events; a resize from an edge; the app's own Command-click is still delivered.
2. **The painter**: the shell-only protocol, the painter app (offscreen), the pieces; shadows and
   corners from geometry (GLES, then pixman as measured). Checks: pictures; the painter killed
   while windows are shown, with nothing changing on screen.
3. **Server frames** for clients that bind `xdg-decoration`: bar, buttons, title, zoom on double
   press, minimize as shade. Checks with a probe that asks server side; real Qt and GTK apps tried
   on our image.
4. **`rouge_window_shape_v1`** in the compositor, then in the framework's Linux backend; the Tasks
   app moved and closed while its script is stopped.
5. **The strip over a not-answering client-drawn window**, and Force Quit with the OS side.
6. **Xwayland**, when it comes: the same frames for X11 windows.

## 7. Questions for the owner

1. **Who draws the frames?** (a) the compositor with its own drawing: fast and simple, but an
   approximation of our look; (b) a desktop process draws each frame live: exact, but a frame's
   bar lags while resizing; (c) the framework's renderer inside the compositor: exact, but a fault
   in it takes the whole desktop down; (d) a desktop process paints the frame's parts and the
   compositor assembles them: exact, never waits, and if that process dies nothing on screen
   changes. **Recommended: (d).**
2. **Which keys move or resize any window by dragging?** (a) Control and Command (macOS has the same keys only behind a hidden setting that is off by default, so it is not a habit anyone brings);
   (b) Command alone (takes Command-click from apps, which use it to add to a selection); (c) none.
   **Recommended: (a).**
3. **What does minimize do until the dock exists?** (a) the window collapses to its title bar, as
   Mac OS 8 and 9 did, and opens again from it; (b) the window is hidden and comes back from a
   menu; (c) no minimize until the dock. **Recommended: (a); with the dock, minimize goes there.**
4. **When an app stops answering, how soon does the desktop say so, and what does closing it do?**
   (a) after 3 s with no answer: the busy pointer and our own bar on its window; closing it offers
   Force Quit; (b) the same after 5 s, as GNOME; (c) after 3 s, and closing quits at once with no
   question. **Recommended: (a).**

**Answered by the owner on 2026-12-21 (D202).** Choice 2: no chord. A window is moved from its frame, from the drag region its app declared, later from the dock and the window overview, and, when its app has stopped answering, by a drag anywhere in it (not in fullscreen). The Control-Command drag of stage 1 is no longer a feature; it stays only until there is another way to take a window out of fullscreen, then it is removed. Choice 3: minimize waits for the dock; until then its button is drawn disabled. Choice 4: a window that is not answering is darkened and shows a spinner, after 3 seconds; how it is closed when it draws its own frame is put to the owner with the Force Quit stage. (Removed with the way back to the desktop, T107. Where this page says "modifier press" or "modifier drag" below, it is now the checks' own press alone, `test_take_out`; it moves and does not resize.)

## Stage 2 in detail

### The measurement: shadows and corners on pixman and on GLES

Smithay's pixman renderer cannot clip by a picture. Its frame keeps its target image private and uses
a mask only for opacity, so no element of ours can draw a window through a corner mask on it. The
software path therefore does what the measurement below costs. It draws the window's body as three
rectangles of the client's own texture (the strip between the top corners, the full-width middle, and
the strip between the bottom corners). It draws each corner from a small copy of the client's pixels
there, multiplied by the mask. The copies are remade on each commit of the window: 4 × r² × scale²
pixels, 2,304 for a 12-point radius at scale 2. GLES clips in a custom texture shader
(`compile_custom_texture_shader`). Shadows are alpha pictures, which both renderers draw as they
are. Neither path needs a change to Smithay.

A throwaway in the compositor (kept under `build/t120/` of the main checkout, not on any branch)
drew the scene in full 200 times, at 2560x1440 with six overlapping windows. Each window had a
40-point nine-slice shadow ring under it and four 12-point corner pieces over it, all generated in
code. Times in ms a frame, waited for:

| Renderer | Scale | Without | With shadows and corners | Added |
| --- | --- | --- | --- | --- |
| pixman | 1 | 0.8 mean, 1.3 p95 | 1.3 mean, 1.4 p95 | +0.5 |
| pixman | 2 | 3.0 mean, 3.2 p95 | 4.6 mean, 4.7 p95 | +1.6 |
| GLES on llvmpipe | 1 | 3.5 mean, 4.5 p95 | 10.1 mean, 12.9 p95 | +6.6 |
| GLES on llvmpipe | 2 | 3.9 mean, 4.9 p95 | 11.4 mean, 15.3 p95 | +7.5 |

So pixman keeps 60 frames a second with a wide margin: 4.7 ms at worst against 16.7. GLES on
llvmpipe pays about 0.1 ms for each of the 72 small draws, and its p95 at scale 2 comes near the
budget. It is not a product path, though: the compositor already chooses pixman when the only EGL
device is a software one. GLES on a real GPU was not measured here: the build machine has none, and
the lab is not mine to use. It is expected to cost nothing, and is to be measured on the lab
machine with stage (ii).

### The protocol between the painter and the compositor

`rouge_painter_v1`, a global offered to the shell's processes only (`is_shell`):

- **Hello.** The painter binds and sends `hello(set)`, where `set` names its piece set (the painter
  app's version and content hash). The compositor keys every piece it keeps by set. When a new set
  arrives, it asks for the pieces now on screen. It switches to them all at once, when every one
  is answered, so that two sets are never mixed on screen; then it drops the old set. A piece the
  painter refuses, or has not painted in 5 seconds, counts as answered (T867): the fallback is drawn
  for that one, the others come in, and a late picture is used when it comes.
- **The compositor asks** with the event `paint(serial, kind, scale, appearance, args)`. `scale` is
  in 120ths. `appearance` is light or dark. `kind` is one of:
  - `button` (close, minimize or zoom, in the normal, hover, pressed or inactive state);
  - `shadow` (active or inactive: one picture with its nine-slice insets);
  - `rim` (the radius: one picture, a nine-slice as the shadow's);
  - `title` (the text, the widest it may be, active or inactive);
  - `cursor` (a name, and a frame number for an animated one).
- **The painter answers** with `piece(serial, wl_buffer, insets, hotspot)` or `failed(serial,
  reason)`. The buffer is the painter's own, an ordinary `wl_shm` buffer. The compositor copies it
  into a picture of its own at once and releases it, so nothing on screen depends on the painter's
  memory or its life. dmabuf is not needed: the pieces are small and painted rarely.
- **Bounds.** A piece has a fixed largest size for its kind (a title 2048 by 256 pixels, a shadow
  512 a side: the design's reach of 59 points at scale 2 around the corners of any radius a window may declare; T329, T155, T622), and the right size for its request. Only so many requests are outstanding at once.
  Late answers are not waited for: the compositor never waits on the painter.
- **Before the first piece, and with no painter:** the compositor draws a fallback made in code:
  three plain discs for the buttons, no title, a plain
  shadow (T329: also when a shadow piece is refused) and the light line on the edge (T828). Hit-testing, moves and buttons work the same with it. The pointer is the built-in arrow.
  When the painter dies, every piece already copied stays: only new or changed titles wait for its
  restart.

### What the framework must be able to do

A kit app with nothing on screen (`hasWindow: false` and no `ShellSurface`) must render several
small pictures off screen. Each is a React tree of its own size and scale, in light or dark, and
each must come back as pixels (width, height, stride, premultiplied ARGB). In kit's words, an API
beside `ShellSurface`: `renderPicture(<Title text=… />, { width, height, scale, appearance })` gives
a promise of a picture, with the Rust twin `kit::render_picture(view, spec)`. The painter app then
answers each `paint` with one.

The closest thing that exists is the inspect `snapshot`. It renders a window's tree off screen to a
PNG (`kit/docs/backend.md`), and the canvas's `shot` and `snapshot-mac` use it. But it renders the
one window a process has, at that window's size. The smallest addition is to render a given tree at
a given size and scale off screen and return the pixels in memory, not a file. Several such
pictures may come from one process with no window. The Wayland side of `rouge_painter_v1` would sit
in the framework's Linux backend and be offered to the app as one call: `painter.serve(request =>
tree)`. Nothing of this is built here; the framework's agent is in those files.

### Cursors ride on this

T106's cursors become pieces of kind `cursor`. Each standard cursor is painted from our vector
drawing at the output's scale, with its hotspot in the answer. An animated cursor, such as the busy
one, comes as a fixed number of frames (for example 30 for one turn), each asked by its frame
number. The compositor shows them in turn at the display's rate, with no round trip a frame. The
compositor's pointer path then needs only to choose a piece by the cursor's name and frame, with the
built-in arrow as the fallback. There is no second mechanism.

### Memory

As things stand, the painter is another kit process of about 300 MB (T242's background: Node and the
renderer on the software GPU). Two things make it small:

- **Paint with the framework's CPU painter**, not the GPU path. The pieces are small and rare, and
  this saves the GPU context and its memory.
- **Exit after painting**, and be started again on demand. The compositor keeps the pieces it
  copied, so the painter is only needed for a new title, a new scale or appearance, or a new cursor
  size. Starting it again costs about 0.8 s, which a new window's title would wait for.

**For the first version, I recommend the CPU painter, and a painter that stays running.** Exiting
after painting makes every new window wait 0.8 s for its title. It is worth measuring once the
painter's resident size on the CPU path is known: if that is small (well under 100 MB), it stays
running; if not, exiting after painting is the next step.

### Sub-stages, each landable alone

1. **The protocol and the compositor's side, with a test painter:** a small Rust program (an
   example, like `probe-client`) that hands over pictures generated in code. Checks: the pieces
   are placed (pictures); the fallback is drawn before the first piece; the painter killed while
   windows are shown, with nothing changing on screen; a new set replaces the old one only when
   complete; oversized or unasked pieces are refused. This needs nothing from the framework.
2. **Shadows and corners from window geometry,** with those pieces, on GLES and on pixman
   (pre-masked corners), measured on the lab's GPU.
3. **The framework's off-screen pictures** (`renderPicture`, and the painter protocol in its Linux
   backend), by the framework's agent.
4. **The real painter app in our look,** replacing the test painter; then server frames (stage 3)
   draw with its pieces.

### Sub-stage (ii) as built

Shadows and corners as above, in `src/frames.rs`, on both renderers by the same way: the body cut
to three rectangles (Smithay's crop element) and the corners copied from the client's shared-memory
buffer through the mask. A dmabuf window (only offered on a real GPU) keeps square corners until
the GLES shader path, which is measured with it on the lab's GPU.

**A shadow's picture is shared** (T629): one for each radius, state (active or not), appearance and scale,
and for each new answer of the painter. To make one takes 0.5 to 0.9 ms at scale 2 (timed on the arm64
build machine), and until then a click on another window made two.

- The eight used last are kept, for all screens together: both states, in light and dark, at two scales. A
  ninth takes the place of the one used longest ago, which is made again when a window next wants it. It
  is never drawn wrong for that: a window keeps the picture it draws until it wants another.
- An active one takes up to 1.0 MB at scale 2, an inactive one 0.4 MB, and as much again as textures. Each
  window had its own before.
- The damage tracker follows an element by its id, so each window has ids of its own for the parts.

Since T377 (2026-12-21), on GLES the corners are cut in a shader instead (`src/render.rs`,
`Rounded`; README, "Shadows and rounded corners"): every window's surfaces, whatever the buffer,
at the design's continuous corner.

Since T563 (2026-12-23) pixman does the same, and the mask path above is gone. That path read the
client's buffer itself, so it refused one shown through a viewport, which is how our own apps send
theirs at every scale but 1: their windows were square there. At a fractional scale it resampled
its corner pieces. Now what is redrawn in a corner is drawn into a small picture at the output's
pixels, by pixman itself, multiplied by the curve's coverage and put in place (`draw_corners`). It
is also what OpenGL ES does if its shader does not compile.

After the two outside readings of T377:
- In a corner only the surface that is seen is cut (a surface is not drawn there under an opaque
  one of the same window), and the dark layer is applied in the program there.
- A change of the cut damages the old and new corner squares, not the output.
- `radius_drawn` is what the last frame drew.

The check's timing, six framed windows at 800x600 drawn in full, 100 frames, on the 10-core build
machine: pixman 0.5 ms p95 without frames, 1.0 to 1.1 with; GLES on llvmpipe 2.2 and 5.5 to 5.7.
The check's bounds are 5 ms (pixman) and 16.7 ms (GLES on llvmpipe).

### Stage 3 as built: server frames

In `src/decorations.rs`, with the painter's pieces (the README, "Server frames", says how it behaves;
the check's `server_frames` step proves it on both renderers).

- **Geometry.** The client's surface is the content and the space places the content; the bar is 32
  points above it, outside the client's geometry, so every number the protocol and the client see
  is the content's. A new window is placed with its whole frame on the output; maximized, the
  content fills the usable area less the bar; the place and size saved before zooming are the
  content's.
- **The bar's ground** (T828) is our own windows' material: what the bar is behind its buttons and
  its title is drawn by the compositor, by the code that draws the material of a window of ours
  (`src/blur.rs`, `src/fill.rs`), so there is one of it and not a copy. The painter has no piece for it.
  - Its color is the design's `--color-material` over the blur, tinted by the wallpaper as every
    material is, in the window's appearance: what its app says, or what its picture does (below). Four numbers in `src/fill.rs`
    (`bar_tones`), which a plain test holds equal to `kit/design/theme.css`.
  - While the blur is off it is the opaque `--color-chrome`. In a frame that draws no blur there for
    another reason (it failed, or was given to others) it keeps its color, over the wallpaper's even
    color (T1608). The desktop never shows through a bar sharp.
  - Bars take part last, after every app's own material (`src/schedule.rs`): past the 32 a frame
    blurs, it is a bar that goes without.
  - It is in front of the app's surfaces, so no app paints over it, and its blur leaves out all that
    is the window's: the surfaces and the shadow.
  - It is cut by the whole frame's rounded outline. It is the same with the keyboard and without.
  - At rest it is one kept picture: nothing is blurred until something behind the bar changes.
  - A window that opens or closes takes its bar and its line along (T1116): both are parts of its
    moving picture, the bar with the color it was last drawn with (`fill.rs`, `Cache::as_drawn`).
- **Light or dark, of an app that does not say it** (T1534, `src/top_edge.rs`). Apps of other makers do
  not know the shape protocol. The person's setting alone would be wrong: apps of older toolkits stay
  light in dark, and some take the setting only as they start. KDE's protocol for it is spoken by KDE's
  own theme plugin, which Qt loads on KDE's desktop only. So the app's own picture says it.
  - **What is read:** the first 4 points of the content, drawn small by our renderer: 64 pixels a row,
    whatever the window's size. In every app looked at (KCalc, SpeedCrunch, KeePassXC, Mousepad) these
    rows were of one tone, 239 to 245 of 255 in light and 35 to 53 in dark, from the very first picture
    on. Further down is text, and content with a tone of its own.
  - **What it says:** a pixel is dark when none of its three colors reaches 112 of 255. The bar turns dark
    from three quarters of dark pixels on and light from one quarter down. Between the two it stays;
    the first time, the greater part decides.
  - **When:** as the window is first drawn, then only once nothing was drawn into those rows for 150 ms,
    and a second at least between two changes. A page that scrolls there or a video never rests, so the
    bar keeps its tone. A change of theme is one picture and then rest. An app that draws there without
    a pause keeps the bar it has until it pauses.
  - **The card is not waited for.** It copies the pixels, and a fence says when it has; we look at the fence
    every 8 ms, 12 times at most, then let the read go and ask again a second later. Until the answer the
    bar has the person's setting (`colorScheme` in `appearance.json`). A window opens by a fade, so those
    frames are hardly seen.
  - **Never read:** an app that says what it is, and one that draws its own header.
  - Only the tone comes out of it. The `windows` report has `top`: `tone` (light, dark, unknown), how often
    it was read, and two times: how long our loop was at it, and how long until the answer was there. No pixel
    is logged or told.
- **Measures** (T828). One table at the top of `src/decorations.rs`, the one of our own window
  frame's short title bar (`kit/packages/components/src/window-context.ts`); a plain test holds the
  two equal. The bar is 32 points high. Its lights are 12 wide and 20 apart, the first one's center
  16 from the bar's start and its top. The pieces and what is made in code without a painter are
  placed by the same table, and so are the lights of a window that draws its own bar.
- **Pieces.** A button's is 14 points, its light in the middle. The title is centered in the window
  while it fits between 74 points from each end, else moved toward the end, and cut only 10 points
  before it (its piece is that room, from 74 to 10 before the end, asked at that width, so a resize
  asks for a new one; at most the kind's bound of 2048 pixels, the title still centered then). Each window keeps its own copy of each piece it draws. **No title text without the
  painter**: the title has no fallback and the compositor draws no text, which is accepted until
  the real painter exists.
- **Hit-testing** is the compositor's: windows front to back; in a window, its popups, its buttons,
  its grips, its surfaces, then the rest of its frame; a press on a frame goes to no client and the
  pointer over it to no window.
- **Where a window resizes** (T448, `src/grips.rs`; the README says it with its values, and where
  each comes from): a band measured from the rounded outline a person sees, 3 points inside it and
  4 outside along every edge (the bar's top included); each corner's square, over the curve's span
  (at least 12 points), the diagonal from 6 points inside the curve to 4 past it, and the whole
  notch. Grips are hit before the client's surface, so a press in the band inside the window
  resizes and the client gets no press, and a leave. The same rule for a shaped window at its own
  radius; none while maximized. Every value can be changed on a running session (`set_grips`),
  and `"show":true` tints the grips over every window while they are tuned.
- **Not answering**: move, resize and zoom are the compositor's; close on a window marked not
  answering is only logged: a click in the window asks (below, "A click in it asks").
- **Minimize** sends the window to the dock (T2390, `src/minimize.rs`). While none is there its button is drawn
  disabled and does nothing. Window shade (in the plan above) is not built.
- **Shadow and corners.** For a frame the compositor draws the radius is ours: `FRAME_RADIUS`, 18
  points (the design's window radius, `rounded-window`; 10 until T450), in `src/decorations.rs`; a painter's set may carry it later.
  The shadow goes around bar and content together; the bar's ground is cut at the top corners, and
  the content at the bottom ones as in (ii). Maximized: square, no shadow.
- **The light line just inside the edge** (T828) is one ring around bar and content together, in front
  of both: the painter's `rim`, a nine-slice placed by the shadow's code. Until then each piece of the bar
  had its part of a square line, which the round cut took away at both corners, and there was none
  beside the content. It is one color with the keyboard and without. None on a maximized window, nor on one
  that draws its own header, which draws its own line. An edge of a nine-slice is only as deep as it
  has something in it, so a ring costs four strips one line deep and four corners.
- **The fallback**'s discs are paler on an inactive window (c0 against 80), so that the window with
  the keyboard shows with no painter. On a window that says it is dark they are 90, inactive 48
  (T812).
- **Not yet**: the hover look (the protocol has it), the title's appearance (light only, as the
  rest).

The check's timing, six server-framed windows at 800x600 drawn in full, 100 frames, on the
10-core build machine, shadows and corners on: pixman p95 about 1.5 ms, GLES on llvmpipe about 7
ms, against the same bounds as (ii).

### Stage 4, the compositor's half, as built

`rouge_window_shape_v1` in `src/shape.rs` (the protocol's XML says what a client may do and what
a hostile one gets). As the design has it: a radius, a drag region, the place of the compositor's
buttons; plus a shaped window gets the resize band, maximized keeps the buttons and the region but
not the radius, fullscreen has none of them, and a server frame wins over a shape. The framework's
half (kit's Linux backend sending them) is the framework's.

After the two outside reviews: coordinates are relative to the window geometry's origin and
brought into ±65536 where they enter, with sums done in 64 bits; nothing is clipped at the commit,
the drag region and the controls' block are taken against the geometry as it is when used (a
subsurface's commit may change it), and a window smaller than the block has no buttons; the drag
region is the primary button's alone, never under a popup, with another button held or during a
grab; the radius is bounded by half the smaller side and an explicit 0 is square; the shape belongs
to the toplevel and is cleared with it; a commit that changes nothing recomputes nothing. After the
second reading: what is drawn and hit (the frame, the buttons, the drag region, the radius) reads
the decoration mode and states the client committed, never the pending ones; the window geometry
is never larger than the surface tree's bounding box (Smithay intersects them), so nothing of the
shape or the frame reaches past what the client has on screen; the client's surface is hit at its
true origin, the clamp being for our own sums.

Version 3 (T858) adds the buttons drawn disabled, `set_disabled_controls`, for a window that has to
stay while it shows work under way. It is a matter of drawing only, in a server frame too:

- A press on a disabled close still sends `xdg_toplevel.close`, and the client does nothing with it.
  If the compositor kept the press, a client that hangs behind a disabled close would never be asked,
  so never found stuck by the framework, and its window could not be closed.
- While the client does not answer pings, its buttons are drawn live.
- So what a hostile client gets is a dimmed button on its own window. It could always ignore a close.
- A window with a server frame has a shape object for this alone. If it goes on to draw its own title
  bar with that object still there, it is a shaped window that declared nothing else: square corners,
  no buttons of ours, no drag region, and our resize band around it, which a window with no shape
  object does not get. A client that wants none of it destroys the object. The framework never comes
  to that: a window of its keeps the title bar it was opened with.

Version 4 (T662) adds the window's own mark, `set_own_mark`: the window shows by itself that its app does
not answer. It is for a client that draws on another thread than its app's code runs on, as our
framework does. While that code is stuck, the client leaves our pings unanswered but still draws its
window, with a layer and a loader of its own, and still reads its events.

- **It counts only while the client does not answer.** Then the dark layer and the spinner of ours are left
  out, and a press on the window's close button sends `xdg_toplevel.close`. In a server frame too.
- **Everything else is as for any client that does not answer:** its popups and grabs are taken back, a
  press moves its window from anywhere and does not reach it, its requests are refused.
- It goes with a commit, as the rest of the shape: the word comes with the frame that has the layer, and
  goes with the first without it.
  A press on the close button that began under the mark is sent, also when the mark goes before the
  button is let go.
- **A client that says it always** and answers is as any other. One that says it and never answers gets
  what it had before this version by answering: no layer over its own window, and its closes.
- **A client whose drawing stops too, after it said so,** keeps the picture that says it. Its window still
  moves, and the closes asked meanwhile reach it when it goes on.

### Fullscreen and maximize: the window's mode (T263, design)

**The rule.** The compositor keeps each window's mode, and only the compositor changes it: `Normal`,
`Maximized`, or `Fullscreen { back: Normal | Maximized }`, with one saved rectangle (`saved`: the
place and size the window had in `Normal`, written only when it leaves `Normal`, sizes through
`shape::geometry` and the rectangle kept on the output). It lives in the window's `WinData`, so it
dies with the toplevel. The mode alone decides placement, what is drawn (frame, buttons, radius,
shadow) and what is hit (buttons, drag region, resize band, bar). A client's request is a wish the
compositor grants by changing the mode, at once; the configure that follows carries the mode's
states and size. The client's acknowledge and commit decide one thing: when its buffer's size
follows. Nothing is placed or decided at a commit. (`decorations::current` keeps the decoration
mode as committed; its maximized and fullscreen fields are replaced by the mode.)

**What a person sees before a slow client resizes.** Into fullscreen: the window is at the output's
origin at once, without frame or shadow, its old buffer centered on a black backdrop that fills the
output (the backdrop is the window's: a press on it reaches no client; the modifier drag works
there). Out of fullscreen or maximized: the window is at its saved place at once, with its frame or
shape, its too-large buffer cropped to the saved size; the crop holds until the client commits a
buffer no larger, or for ever if it does not. Into maximized: placed at the usable area's origin,
its buffer drawn as it is, cropped to the usable area.

**Transitions.** "Saved" is written only on leaving `Normal`; "back" is where leaving fullscreen goes.

| In mode | Event | New mode | Saved | Configure |
|---|---|---|---|---|
| Normal | set_fullscreen | Fullscreen{back Normal} | written | yes |
| Normal | set_maximized, zoom button | Maximized | written | yes |
| Normal | unset_fullscreen, unset_maximized | Normal | kept | one, unchanged |
| Maximized | set_fullscreen | Fullscreen{back Maximized} | kept | yes |
| Maximized | unset_maximized, zoom button | Normal at saved | consumed | yes, saved size |
| Maximized | set_maximized, unset_fullscreen | Maximized | kept | one, unchanged |
| Maximized | modifier press on it (at the press) | Normal under the pointer, **flagged**; the way out's other effects (below) | consumed | yes, saved size |
| Maximized | bar drag, ours or the app's own (a client's move request; at the first motion) | Normal under the pointer | consumed | yes, saved size |
| Maximized | client's resize request | unchanged (refused) | kept | none |
| Fullscreen{b} | client's move or resize request | unchanged (refused) | kept | none |
| any | a mode change, unmap or destroy during a move or resize | the move or resize ends first | — | the resize's last one only if still Normal and mapped |
| Fullscreen{b} | unset_fullscreen | b (Normal at saved, or Maximized) | consumed if b is Normal | yes |
| Fullscreen{b} | set_maximized | Fullscreen{back Maximized} | kept | one, unchanged |
| Fullscreen{b} | unset_maximized | Fullscreen{back Normal} | kept | one, unchanged |
| Fullscreen{b} | set_fullscreen | unchanged | kept | one, unchanged |
| Fullscreen{b} | the way out (a modifier press anywhere, at the press; the reserved key later), this window under the pointer | Normal under the pointer, **flagged** | consumed | yes, saved size |
| Fullscreen{b} | the way out, this window not under the pointer | b, **flagged** | consumed if b is Normal | yes |
| any | the way out, this window the keyboard's or under the pointer | unchanged (a maximized one under the pointer: the row above), **flagged** | kept | none |
| any | set_fullscreen, or a fullscreen grant at map, while flagged, or within the quiet time without a press since | unchanged (a grant at map: Normal) | kept | one, unchanged |
| any | acknowledge, commit | unchanged | unchanged | none (the buffer size follows) |
| any | client never answers | unchanged; drawn by the rules above | unchanged | none |
| any | unmap (null buffer) | Normal, nothing saved; placed again at map | cleared | the initial one again |
| any | toplevel or client destroyed | gone with the window | gone | none |

Every order of maximize and fullscreen goes through these rows; a request that changes nothing is
answered with one configure carrying the states unchanged (xdg-shell has the compositor answer each
of these requests; an earlier review's finding 8 holds it) and nothing moves or is redrawn; two
requests before a commit are two mode changes, each complete.

**The guarantee** (this replaces the per-app mark of the first two rounds). The person can always
leave fullscreen at once with the compositor's own gesture. **The way out** (`mode::take_out`) is
one action that depends on no hit test and on no window's mode, needs no motion, and asks nothing of
a client. The modifier press calls it first, wherever it is and before anything else of the press;
the reserved key will call it too, in one line. In order, it:

- dismisses the popups of every window it touches;
- ends every grab on the seat: a client's popup grab, our own move or resize, and a drag and drop
  in flight, which is **cancelled, not dropped** (its source is told so and no drop is delivered);
- forgets every serial a popup grab could be asked with (and a key's or a button's release is never
  one), so a client cannot take the pointer and keyboard back with one from before, or with the
  release of the way out's own keys;
- brings **every** fullscreen window out, of any app, mapped or waiting to map: the one under the
  pointer to `Normal` under the pointer, at the same point of it; the others to where leaving goes;
- flags each window it touches: those brought out, the window with the keyboard, and the window under
  the pointer, whatever their mode;
- starts the quiet time.

Then the modifier press moves the window under the pointer (a popup's: its toplevel's), or resizes it
from its edges if it was `Normal`; a maximized one comes out under the pointer and is moved. The
window is `Normal` at once, never set from a commit, its too-large buffers cropped to the saved size.
Nothing a client does before the press (it sees the modifier keys, and may leave fullscreen, take a
popup grab, or put a window above) or after it (an unmap, a destroy, a new request) undoes it. This
is for one output, as today; with several outputs it becomes "on the output where it happened". Two
small states follow:

- *A flagged window stays out until the person clicks in it.* Its `set_fullscreen` is answered
  with a configure without the state, also after it unmaps and maps again, until a pointer press
  that the compositor itself hit-tests, at the moment of the press, onto that window's own content
  (not its frame, its backdrop or a popup; not read from where the pointer's focus was left) and
  delivers there. Keys never lift it.
- *Nothing else can cover the screen for ten seconds after the way out*, so the person always has
  the desktop for that long. For ten seconds (`mode::QUIET`) fullscreen is granted only to a window
  the person has pressed in, as above, since; every other request, from any app or connection,
  mapped or at its first map, is refused (a window that asked to start fullscreen maps `Normal`).
  After the ten seconds every window not flagged is granted fullscreen as on any desktop (a game that
  starts fullscreen does).

*What it costs an honest app,* as long as the way out is a pointer chord, which is also how a window
is moved: after any modifier drag, the window dragged and the window with the keyboard cannot go
fullscreen until the person clicks in them (a key does not do it, so an app's own fullscreen key
right after moving its window is refused until a click); and for ten seconds after any modifier drag,
no window anywhere goes fullscreen unless the person has pressed in it since (a game or a video
started in that time opens in a window; a double-click into a player still makes it fullscreen,
being a press in it). When the reserved key exists it calls the action, and the modifier drag goes
back to being only a move, with no flag and no quiet time: the costs to honest apps end there.

*Limits, stated.* An app that comes back every ten seconds with a new window or a second connection
is not stopped by this; it is ended with Force Quit (stage 5). A rule tied to the app's identity,
rather than to a window or a connection, waits for sandboxed apps, whose identity the compositor
will know. A normal window may be as large as the screen and transparent: a client that keeps
mapping one on top covers what is under it as any window of that size does (its bar is visible, any
fullscreen window is out and flagged); the reserved key and the overview answer it. And a press the
person means for the desktop behind a transparent window is a press in that window, which lifts its
flag (or lets it go fullscreen within the ten seconds). Checked by: the press on a client that has
stopped reading; on one that unmaps and maps again between the press and the release; under a popup
grab, on a fullscreen window and on a normal one (a screen-sized popup); on a client that leaves
fullscreen, plain or back to maximized, when the modifier keys arrive and before the press; on a
normal window of the screen's size above a fullscreen one; on one that keeps committing output-sized
buffers and asking for fullscreen again; a new window, of that client and of a new connection,
within and after the ten seconds; another app's fullscreen window behind; a popup grab asked again
with a serial from before; keys, a press on the bar, on a popup and under a layer mapped beneath a
still pointer, which lift nothing, and a press on the content, which does; each read by picture and
by `windows` (mode, place, size drawn, frame).

**What a fullscreen window covers.** The front window in `Fullscreen` is drawn and hit above the
background, bottom and top layers (a future bar or dock is a top layer), and below the overlay layer
(the lock screen, critical notices, the volume display), which always keeps the pointer; a layer
surface holding the keyboard exclusively keeps it. Its popups are drawn and hit above it, as any
window's. A fullscreen window that is not in front covers nothing it would not cover otherwise. The
desktop's own layers will be placed when the pieces come.

**The backdrop** is black and the window's: a press on it reaches no client, nor its release
wherever the pointer is then (a press that went to no client and started nothing of ours keeps its
release from clients too: the way out's press on no window, a frame's or backdrop's), the pointer over it is
the default one (not the client's last cursor; so over every part that is no client's: a frame,
nothing), and the modifier press on it takes the window out as anywhere else.

Minimize has no variant and no row: what it does is the owner's open question; the mode is an enum
so that it can be added.

**What each rule answers in the two outside readings.** First reading: decisions read from pending
state (a client that never acknowledges loses its frame and buttons) — the mode is the truth, not
the client's states; the restore rectangle lost between maximize and fullscreen — one saved
rectangle and `back`; the window moved at the request rather than when current — moved at the mode
change, the backdrop and the crop covering the time until the buffer follows; repeated or empty
requests sending configures — the "none" rows; leaving fullscreen without the app (the
coordinator's addition) — the modifier drag and the reserved key rows. Second reading: pending
state still read in two places — the window mode has one reader, and the decoration mode already
reads the committed one (6c6d82e7); the restore lost on unmaximize while fullscreen — that row
changes `back` only; lost on unfullscreen then fullscreen before a commit — mode changes do not
wait for commits and `saved` is written only on leaving `Normal`; a window dragged out snapping back
at the next commit, or staying fullscreen when the client never acknowledges — nothing is placed at
a commit, the crop, and the taken-out flag; unmap and map leaving a placement flag — no such flag,
unmap resets the mode; an unsanitized size saved — sizes through `shape::geometry`, the rectangle
kept on the output.

**As built** (`src/mode.rs`, all of the mode's handling; the rest asks `mode_of`, `mode_clip`,
`mode_backdrop` and hands requests to `mode_ask`, `mode_zoom`, `take_out`, `mode_take_out`): a window that never
was `Normal` on the output (mapped maximized or fullscreen) has nothing saved, and leaving goes to two
thirds of the usable area, centered. A window maximized or fullscreen is taken out by the modifier
press, then moved, never resized. Found on the way: what is under the pointer held the layer
map's lock while hitting windows, and a maximized window's clip asks for the usable area, which
takes that lock (a deadlock, seen with a debugger); the map is now locked for each look only.

**Checks first**: each row of the table on a client that answers and on one that has stopped
reading; maximize and fullscreen in every order of two and three, the saved rectangle compared at
the end; two requests before one commit; the guarantee's three clients; unmap and map again in each
mode; sizes near the integer limits; a fullscreen window above a top layer and below an overlay one;
the frame time with six windows, one of them fullscreen.

**The second reading's corrections** (both outside readings of the first build agreed on the
diagnosis: the compositor owned the mode, but several decisions still followed the client's current
geometry, or what was granted before the person took the window out).

- *One effective rectangle.* While a window back in `Normal` is cropped, it **is** the saved
  rectangle: `mode::effective`, read through `shape::geometry`, gives the saved size to everything
  of the window (frame, bar, buttons, shadow, corners, controls, resize bands, the size a resize
  starts from, what is saved next), and its surfaces are drawn and hit only inside it, cut by their
  real bounding box (a subsurface reaching out is cut too), not by the geometry they declare. The
  crop lifts when the client's geometry is at most the saved size **and** its surfaces lie within
  that size and 32 points around it (`SHADOW_ROOM`: libadwaita draws a client-side window's shadow
  as `0 0 14px 5px`, about 19 points, and keeps 20 transparent points around a tiled one; GTK 3's
  Adwaita reaches about as far); a `set_window_geometry` alone never lifts it. Saving reads the
  effective rectangle, so maximize-then-unmaximize, or a second fullscreen before a commit, cannot
  turn an output-sized buffer into the saved size. Popups are not the parent's body: drawn and hit
  above it, never cut by its crop.
- *Limit, stated:* once the crop has lifted, the window is an ordinary window with an ordinary
  window's powers: it may draw outside its geometry, as every client-decorated app does. Normal
  windows are not clipped in general; that is not this change.
- *The take-out (third round; it replaces the mark).* The second reading found the mark leaky: the
  take-out waited for the first motion, so a client could unmap before it, and a popup grab made the
  press skip the modifier drag altogether (N1, N2); a key, or a press sent to a focus the scene had
  left stale, lifted it (N3, N5, N12); and a second connection was never marked (N4). The flag is
  per toplevel (`Escape`, kept in its surface's data so that it lasts through unmap and map) and
  `last_take_out` starts `QUIET`.
- *The way out, fourth round (the narrow reading of the third).* As first built, the take-out was
  hit-tested on one window and depended on that window's mode at the press, and the reading found
  three ways around it: the modifier keys reach the focused client before the press, so it could
  leave fullscreen just before and gain everything back after (N1, also with a popup grab taken on
  the Control key's serial); a screen-sized popup grabbed on a normal window took the press, with no
  bar to escape by (N2, the general trap, not a fullscreen one); and a normal window above a
  fullscreen one took the press, which never reached the fullscreen window (N3). So the way out is
  now `take_out`, which depends on neither, called first at every modifier press (the guarantee
  above). Neon's finding 2 (after the way out the client kept the keyboard and its key serials, and
  grabbed again at once) is closed by forgetting the serials and by recording presses only. A refused request is answered with
  the reply alone (what the last configure carried, unchanged; nothing redrawn), logged once per
  toplevel and take-out. The press that lifts the flag, or lets a window go fullscreen within the
  quiet time, is the one `button_input` finds under the pointer itself at the press, with no grab,
  and delivers to that same surface, inside the window's effective rectangle and not a popup. The
  pointer's focus follows the scene without a motion (`pointer_follow`: after commits, layer
  changes, and windows placed by their mode, at the loop's pass and before each press with no
  grab), so a press goes where the person sees. Maximize stays allowed while flagged (a maximized
  window is under the top layer and is no trap). The bar drag of a maximized window takes it out at
  its first motion, flagging nothing, and so does a client's move request on it (its app's own
  title bar dragged: "unmaximize by drag", T303).
- *A grab and a mode never overlap (ruling 3).* A move or a resize exists only while its window is
  `Normal`: a client's resize request on a maximized or fullscreen window is refused, and so is a
  move request on a fullscreen one; a move request on a maximized one takes it out at the first
  motion (above), before anything moves.
  A mode change of the window, its unmap or its destruction ends a move or resize on it at once,
  before the mode's own size and place are written (`end_move_resize`; the grab's record is
  `grab_window`); a resize that ends on a window no longer mapped or `Normal` writes no size and
  sends nothing. A resize's placement at a commit (the opposite edge kept) runs only while the
  window is `Normal` and mapped, and waits for the client to reach the resize's last configure,
  also one held back by the bound of 64 (`mode::Awaited`: held, then the serial of the configure
  that went for it).
- *The crop (ruling 4).* It stays a stored size: it cannot be derived from the buffer, because once
  the client has fitted it is an ordinary window, which may grow again on its own. But it is read
  only in `Normal`, through one function (`crop_of`, behind `effective` and `shape::geometry`, which
  the bar, the buttons, the content rectangle, the drawing and the press that lifts the flag all
  read); it is cleared on entering `Maximized` or `Fullscreen` and when an interactive resize starts
  (the person has then chosen a size); and it lifts only at a commit made after the client
  acknowledged the restore's configure (an earlier commit that happens to fit says nothing about
  the restore). A desynchronized subsurface's own commit is a commit of the window for this.
- *Bounds (ruling 5).* A popup's repositions are bounded as a toplevel's configures: at most 64
  outstanding, the latest token answered at its next acknowledgement (and one configure each, not
  two). The take-out keeps the point pressed on the window, bar included. A move keeps some of
  every window reachable: at least 40 points of it across on the output (`MOVE_REACH`), and its top
  (its bar's, on a server frame) between the usable area's top and 40 points above its bottom, so
  behind neither the menu bar nor the dock. The edges that a resize moves stop at the same places, and
  a resize leaves at least 40 points each way (T122). A window that this no longer holds for comes
  back by as little as that takes: its client took another size, or the menu bar or the dock came
  over it (`Comp::reach_again`). The copy out of a client's pool puts its barrier on the destination, as its comment said
  and its code did not (it passed `()`; read in the IR of a small sample, that too gave the
  barrier with its memory clobber and the guard read after it, so it was the comment that was
  wrong, not the fence), and the corner copies make their memory before the pool is read.
- *Nothing placed at a commit.* A fullscreen window's place is the output's origin and a maximized
  one's the usable area's (less the bar), whatever its buffer; a fullscreen window's smaller buffer
  is centered by an offset applied in one place to drawing and to hits (`mode_offset`). A change of
  the output or of the usable area re-fits maximized and fullscreen windows, mapped or waiting to
  map with a configure out, and sends a configure only when the size or states it carries change;
  a saved rectangle is brought onto the usable area when it is consumed as well as when written. A
  change of decoration leaves a window in another mode to the mode.
- *Before the initial configure*, requests fold into it: the first exception to "each request is
  answered with a configure".
- *At most 64 configures outstanding* for a toplevel (`mode::OUTSTANDING_MAX`): Smithay keeps every
  configure sent until it is acknowledged, so a client that reads and never acknowledges would
  grow that list without end. While 64 are outstanding no further configure is sent to it, whoever
  causes it (our resize and refit, its own requests, the focus, the decoration); the latest state
  it is owed is kept (one owed configure, not a queue) and goes out at its next acknowledgement.
  No protocol error: a client that never acknowledges stops receiving configures, the memory is
  bounded, and a buggy but harmless app is not ended by us. The compositor's own record (the
  mode, a take-out, a refit, the drawing) never waits on this; only the message to the client
  does. This is the second exception to "each request is answered": answered late, with the
  latest state.
- *Plain faults:* sums on output and usable rectangles in `mode.rs` are made wide and clamped
  without panicking on an empty area; the take-out's proportion is held in 0 to 1 over what was
  shown and the result kept on the usable area with its bar reachable; the default pointer over a
  frame and the backdrop is Smithay's own (the pointer's focus leaving a client's surface sets the
  default image, `input/pointer/mod.rs` at the pin), so the unused field for it is gone, and checks
  read it by picture; a covered surface's frame callbacks are sent on our own one-second throttle,
  woken at the earliest deadline, a failed wake-up registration logged and tried again at the next
  frame.

### A window whose app is not answering (D202 point 2, as built)

**A click in it asks** (T2857, `src/questions.rs`). The primary button let go where it was pressed, in
the window's content, asks the person whether to wait for the app or to force it to quit: the click
counts at the lift. (In fullscreen, where a drag moves nothing, it counts at the press.) The compositor
tells the desktop's program which app, as one of the system's questions, and the program draws the
message on the question's surface, which the compositor puts over the middle of the window. A drag moves
the window as before, and the bar, the buttons and the edges ask nothing. One for a copy of an app, one
at a time. It goes by itself when the app answers, the window is out of sight (minimized, its desktop
left) or gone, or the screen locks; after it was answered a click brings nothing for 5 s. No click
reaches the app: it is given none while it is marked. Force Quit is the program's own: of the start of
the window's copy where the compositor can tell it (awake.rs, `copy_unit`; an X11 app's is its app's
scope), so that the app's other copies and what they have not saved stay; else by the dock's way.

**When.** The compositor pings a client only at an act of the person on one of its windows that
the compositor itself saw: a press or a key it delivered to the window, a press on the window's
frame, or a close it sends; never at a client's own request (a move or resize request is answered
without one). At most once a second; no pong within 3 s and the client is *not answering*. A hung
app nobody touches is not marked, as on macOS, where the spinning cursor appears only when you use
the app. The state belongs to the client's connection (one record however many `xdg_wm_base` it
binds, none once it is gone), so all of its windows show it. A ping sent through a bind the client
has since destroyed can never be answered: it is forgotten, marks nothing, and the next one goes
through the window's own bind. A client gone before its timeout is forgotten without a word. At
the moment it starts, what the client held of the person's input is taken back, as at the
take-out (`mode::release_input`): its popups are dismissed, and the last grab it was given (a
popup grab, a drag and drop it started, which is cancelled, a move or resize it asked for;
`Comp::client_grab`, recorded when it is installed) ends if it is still the pointer's or the
keyboard's, its serial says so; the keyboard goes back from the popup to its toplevel. The
compositor's own move of its window is kept. While it lasts, the client is refused popup grabs,
moves, resizes and drags, and a popup it makes is dismissed at once.
It ends at the pong (`client_pong`): the layer goes at the next frame, what each of its windows
kept for it is dropped then, shown or not, and a drag already in progress runs until the release.

**What is drawn** (`frames::stuck_prepare`). Over the window's content, a black layer at 35%
(`STUCK_DIM`), drawn by the compositor and asking nothing of the app: one solid element for each
rectangle the window's surfaces are cut to (its body between rounded corners, or its effective
rectangle, cut by its mode's clip), and its rounded corners' copies darkened the same way, so the
layer follows the round corners. Our own bar and buttons on a server-framed window are not
darkened, because they still work; a window that draws its own frame is darkened whole, because
its controls are dead. Its popups are not darkened. A spinner, 32 points square, is centered on
the content: the system's ring-and-arc (kit/design/cursors/ours/draw.mjs, `SPIN`), one clockwise
turn every 960 ms. The painter draws it as one piece, kind `spinner`: a sheet of its 116 phases,
11 cells a row, at most 92 pixels a cell (about 2.9 pixels a point; at a higher scale the cell is
drawn scaled), so the sheet stays under 4 MiB. There is one cell buffer for the whole compositor
(`Spin`): the phase is the clock's (`start` elapsed, modulo the turn), read once a frame and the
same for every window, so the cell is copied from the sheet at most once a frame whatever the
number of stuck windows, and each window draws that one buffer. A frame with N stuck windows costs
N solid rectangles for the layers (at most three each), N draws of the one cell, and one copy;
measured with 200 stuck windows of one client on pixman: 0.4 to 0.6 ms a frame (mean), within the
frame-time bound. One phase a frame at most, so up to 120 a second at 120 Hz and fewer at a lower
rate, the turn's speed the same. Smithay's elements cannot turn a picture by an arbitrary angle (only quarter turns), so
the turning is in the sheet. With reduced motion (the desktop's program
says it, T1731; the README) it holds the first phase, and has one fade of 180 ms as it comes and one as it
goes, in its place (T1936; `Ring`): the frames of a fade are asked for by the same timer, and none between
the two. The layer still comes and goes at once. When the painter has no sheet (absent,
late, or a painter that does not know the kind and answers `failed`), a still ring drawn in code
takes its place, as the cursor's arrow does: nothing turns without the painter. The darkening never
waits on the painter. A window that shows by itself that its app does not answer gets neither (above,
version 4). The spinner is clipped to the content (as its mode's clip cuts it), and a
content smaller than 16 points a side (`SPINNER_MIN`), or cut to nothing, gets none. Whether other
windows hide it is not looked at (an earlier rule, "not under a window above", was wrong both ways:
a hidden spinner kept turning behind a backdrop or a layer, a visible one froze under a translucent
window): a timer of its own (`Spin::timer`) asks for the next frame while at least one stuck window
draws a spinner on the output with the painter's sheet and motion is not reduced, and nothing is
asked otherwise. After the app answers, a timer already armed asks for one more frame: accepted.

**Input meant for the app while it is stuck.** The window's content and popups are no client's,
as a frame is (`Part::Stuck` in `window_hit`): the pointer over them is the default arrow (its focus
leaves the app), a press goes to no client and starts the compositor's move, as a press on a bar
does; on a maximized window by the bar's rule (taken out at the first motion); on a fullscreen
window a press does nothing (the way out is the take-out). The window's frame (a server frame's
bar, buttons and edges, a shaped window's controls) is hit before any of its surfaces, so a popup it
left over its bar does not take the close button's press. With another button held, a press on its
content does nothing, server-framed or not. Scrolling over it reaches nobody. Keys
still go to the app and queue in its connection, as macOS queues typing for a busy app; dropping
them would lose what the person typed ahead into an app that was only slow. Each press pings, so
the state lifts as soon as the app answers. None of this input lifts a fullscreen flag, because
none of it is delivered. The pointer's focus is checked again when the state starts and ends.

**Checks** (`stuck` in test/headless-check.py; each seen failing before the change): a probe that
stops reading, acted on: its content is darker by the layer, its center is the spinner, and two
pictures 200 ms apart differ round it; a drag from anywhere in it moves it, and the app sees no
button but the press that pinged it, and the three keys typed meanwhile; when it reads again, the
layer and the spinner are gone within a second. A server-framed window: its content darkened, its
bar not, and the bar still moves it. A rounded window: its corners darkened as the rest. Maximized:
a drag in it takes it out; fullscreen: nothing moves. With no painter, a still ring; with reduced
motion, one phase held, no frame while it is there, and at half its strength in the middle of each fade
(T1936). Then the outside reading's points: a client holding a popup grab that
stops answering has its popup dismissed and its window moved by a drag, and is refused a grab
while stuck (S1); a move request with a serial of nothing sends no ping (S2); a window on a second
`xdg_wm_base` of the connection is stuck with the first (S3); two hundred stuck windows of one
client: one copy of the cell a frame, the frame time within its bound (S4); a covered stuck window
keeps its timer (S5); the close button wins over the client's popup on the bar (S6); the spinner
stays inside a 24-point window, and a 12-point one gets none and asks no frames (S7); with another
button held, a press on a stuck window moves neither kind (S8).

### Open points

- **An event giving the controls' block's size.** In version 1 the block (52 by 12 points) is the
  compositor's and the client takes its size from its own theme, the numbers the painter draws
  with. A later version may tell it.
- **The reserved key to leave fullscreen** (T263, above) comes with the shortcuts.
- **A banner past the 32 blurs of a frame shows the desktop sharp through its color** (T1608, T2491). Any
  other material without a blur has the wallpaper's even color behind it. A surface whose blur follows its
  own pixels (`set_tint`) has not: the color would be seen where it paints nothing. It would have to be cut
  by those pixels, as the blur is. Left as it is, because so many blurs at once are rare.

- **Who may be the painter (for sub-stage (iv)).** Today any shell process may bind the painter's
  global, and a new one replaces the painter. Every shell process is declared by a root-owned file,
  so this stays inside the trusted tier. When the real painter exists, the global is to be offered
  to the piece declared as the painter, and to no other.
- **GLES corners for dmabuf windows**: the shader path is built (T377); still to be seen on a
  real GPU (the laptop, and the image in the GPU virtual machine).
