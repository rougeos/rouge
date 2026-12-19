# Window frames, and a way to handle a window that never depends on its app

Design for task T120 (D93; open question Q211). Nothing here is built yet. It serves D86 (no single
app, and no single piece of the desktop, can take the desktop down), D84 (the way back always
works), D80 and D63 (the look is ours, classic macOS behaviour), and spec 15's "the compositor can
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
| How | Textured rectangles, a text rasteriser and corner/shadow shaders of the compositor's own | A kit shell process draws every window's bar and edges as surfaces the compositor attaches to the window, at every size | The compositor calls the framework's renderer to draw frames in its own process | A kit shell process (the *painter*) renders the frame's **pieces** offscreen: the bar's ends and middle, the three buttons in each state, each window's title text, the shadow as a nine-slice, the corner mask. The compositor stretches, places and hit-tests them, and does move, resize and close itself |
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
  place: start edge and centre line);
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
  server-framed window and for a window that declared a corner radius (our own apps). The app draws
  neither (kit's `WindowFrame` with `isAppWindow` already draws no edge and no shadow).
- **How it learns the bounds:** `xdg_surface.set_window_geometry`, which says where the visible
  window is inside the surface; the shadow is laid around that rectangle, and the corners of the
  content inside it are clipped with the mask.
- **The radius:** `set_corner_radius` (section 4). A window that does not declare one gets no
  shadow and no clip from us: a GTK app draws its own shadow outside its geometry, and a second one
  would double it.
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
2. **Which keys move or resize any window by dragging?** (a) Control and Command, as macOS does;
   (b) Command alone (takes Command-click from apps, which use it to add to a selection); (c) none.
   **Recommended: (a).**
3. **What does minimize do until the dock exists?** (a) the window collapses to its title bar, as
   Mac OS 8 and 9 did, and opens again from it; (b) the window is hidden and comes back from a
   menu; (c) no minimize until the dock. **Recommended: (a); with the dock, minimize goes there.**
4. **When an app stops answering, how soon does the desktop say so, and what does closing it do?**
   (a) after 3 s with no answer: the busy pointer and our own bar on its window; closing it offers
   Force Quit; (b) the same after 5 s, as GNOME; (c) after 3 s, and closing quits at once with no
   question. **Recommended: (a).**
