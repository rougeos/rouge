# Blur behind a surface: the compositor's part of the material

Task T530, question Q96. The look is settled by D226: a translucent tint over a 30 pt blur of
what is behind, with that backdrop's saturation raised 2.4 times. Inside a window the renderer
draws that blur from the window's own pixels; what lies behind the window is the compositor's.

Status: ruled on by the kit coordinator on 2026-12-22 (below, where each ruling applies); being
built on `kit/t530-blur-behind`. Measurements marked MEASURE are not taken yet.

## 1. The request

A surface says: "this part of me is material". The compositor then draws, behind that part, a
blur of everything below the surface in the scene, and the surface's own translucent pixels (the
tint) are drawn over it as always.

- It is per `wl_surface`, so it works the same for a toplevel, an `xdg_popup` (menus leaving
  their window, T535) and a layer surface (the menu bar and the dock, D226). A subsurface may
  set it, but this first version does not draw it there.
- It is double-buffered, applied at the surface's commit, so a popup can set it before its first
  buffer and its first frame is already blurred (D70).
- The part is a few rounded rectangles in surface-local points, each with its own corner radius
  drawn as the design's continuous corner. A menu is one rectangle inset by its shadow margin; a
  unified window's chrome is the window's rectangle at the window radius (the opaque card on top
  hides what is under it, and costs nothing: below, 5).

## 2. Which protocol

| | `ext-background-effect-v1` (staging) | KDE's `org_kde_kwin_blur` | one of ours, `rouge_material_v1` |
| --- | --- | --- | --- |
| In Smithay at our pin | yes, with double-buffered state | no | ours to write, like the shape |
| Who uses it | other desktops implement it, and toolkits ask for it | older apps on other desktops | our framework only |
| What a client says | a `wl_region` of rectangles | the same | rounded rectangles, at most 16 |
| Rounded corners | no | no | yes, the continuous corner |
| Told whether blur is drawn | `capabilities`, sent at bind (Smithay sends nothing later) | the global's presence | an event at bind and at every change |
| Bounds on the region | none in the protocol | none | in the protocol, protocol errors |

**Ruled: ours first, the public one after, one set of internals.**

- Stage 1: `rouge_material_v1`, beside `rouge_window_shape_v1`, for our apps: it says exactly
  what our material is (rounded rectangles, our corner) and tells whether it is drawn, also when
  that changes. It is what the owner's first look needs. The protocol is
  `protocols/rouge-material-v1.xml`.
- Stage 2, a separate change once stage 1 has been seen: `ext-background-effect-v1`, from
  Smithay's code, so that other toolkits' apps get their blur: rectangles with square corners,
  clipped by the window's shape radius when it has one; the same internals and bounds. A surface
  that uses both is drawn by ours. Stage 2 does not hold stage 1.
- The older KDE protocol is not offered.
- With only the public protocol, a menu's corners would show the blur square past its rounded
  edge, or be approximated by stairs of rectangles.

The objects:

- `rouge_material_manager_v1`, offered to every client. Event `state(drawn: uint)` at bind and
  whenever it changes: 1, the compositor draws the blur; 0, it does not, and a client draws its
  opaque form. Request `get_material(id, wl_surface)`.
- `rouge_material_v1`: `set_rects(array)`, the whole set at once, five `int` a rectangle
  (x, y, width, height, radius); an empty array is none. `destroy`: none at the next commit.
- Errors: a second object for a surface, an array that is not whole rectangles or holds more
  than 16, a radius above 32 points, a request after the surface is gone.

## 3. Who owns the look

Ruled: the client marks where, the compositor decides how.

- The blur's size (30 pt, as the renderer's standard deviation, so 30 device pixels at scale 1
  and 60 at 2) and the saturation (2.4) are the compositor's constants. One material (D226); no
  client can ask for a larger, costlier blur, or for an effect of its own.
- The tint stays the client's own pixels: the compositor draws no color of its own, so light and
  dark, and a future change of the tint, need nothing from it.
- What it draws is exactly D226's backdrop step: blur, then saturation, over which the client's
  pixels go. The renderer does the same inside a window, so the two meet without a seam.
- That is checked as pictures (ruled): the same backdrop under the renderer's in-window material
  (`bg-material` with `backdrop-material`) and under the compositor's, at scale 1 and 2. Proposed
  tolerance: a mean difference of at most 2 levels of 255 a channel, and at most 8 at any pixel
  farther than the blur's reach from the picture's edges (the two filters differ in shape near an
  edge, and the renderer's blur is not exactly Gaussian either). MEASURE: the difference as built.

## 4. Where it is drawn

- **Behind**: everything below the surface in the scene: other windows, layers, the background.
  For a popup that includes its own parent window. For a window, not its own shadow: the
  material is drawn in front of the shadow (whose slices reach under the window's edge, by its
  radius) and the shadow is left out of what it blurs, so the material neither darkens at the
  window's edges nor shows a band there.
- **Corners**: each rectangle at its own radius; a toplevel's rectangles also cut by the window's
  rounded outline (its shape radius), as its surfaces are. On OpenGL ES by the corner program
  that already cuts windows; on pixman by a mask applied as the blurred picture is made.
- **Seen**: the blur is made only where it is seen. That is computed from the compositor's own
  stacking, never from anything the client states about others: the material's rectangles in
  the output's pixels, cut to the output, less the opaque regions of every element in front of
  it in the frame (the surface's own opaque pixels, other windows, layers, the pointer). What is
  left gives the box that is blurred; nothing left, nothing is blurred and nothing is kept new.
  So a material partly off screen is blurred on screen only, and a window under another is not
  blurred where the other covers it (at most 64 rectangles in front are taken off; past that it
  is blurred where it may be hidden: more work, never a wrong picture).
- **Transparent there**: a surface that marks material and draws nothing there (alpha 0) shows
  the bare blur. That is allowed: the blur is drawn because it is marked, whatever the pixels,
  and its cost is the bounded one below (8).
- **Fullscreen**: nothing is blurred; what is behind is the black backdrop, so the result is the
  same. **Maximized**: blurred, the wallpaper and the bar behind, square corners.
- **Moving, resizing**: the blur follows in the same frame. A window dragged over a busy desktop
  is blurred again every frame (that is the case to measure, below, 7).
- **Scales**: the blur is sized in device pixels, 30 times the scale, at 1, 2 and every
  fractional scale; in the shrink way it is drawn in the composed picture, at its whole scale.
- **Nothing comes back**: no event carries pixels, sizes or colors of what is behind.

## 5. How it is drawn and what is kept

Before the frame's own pass, for each surface with material, back to front:

1. The part of its rectangles that is seen (less opaque pixels in front of it and its own opaque
   region) gives a box, in the output's pixels. Nothing seen: nothing drawn, nothing kept new.
2. If what is behind changed inside that box and its margin (the reach of the blur: about three
   standard deviations), the elements behind are drawn into a picture of the box and its margin,
   and blurred.
3. In the frame, the blurred picture is drawn where the rectangles are, cut at the corners, and
   claims those pixels as opaque, so the pass does not draw what is behind there a second time.

The blur on OpenGL ES is the dual filter of Bjørge's 2015 talk on bandwidth-efficient rendering:
a chain of passes that each halve the picture (five taps), then as many that double it (eight
taps); the last one also applies the saturation and crops the margin. The number of passes and
the taps' offset are chosen from the size wanted: five halvings give a standard deviation of
about 30 pixels, six about 60 (fitted on the filter's impulse response). Written for this.

Damage and cache:

- A surface's blurred picture is kept between frames, with its own damage. It is made again only
  when something behind it changed within its box and margin: an element there that is new, gone,
  moved, or reports damage there since the last frame. A commit of the window itself (its own
  pixels over the blur) redraws the picture, not the blur.
- So an idle desktop blurs nothing; a clock ticking under a menu re-blurs that menu only; a
  window moved over the wallpaper is re-blurred each frame.
- Kept: one picture a surface with material, the size of its seen box (MEASURE: a 1000x700 pt
  window at scale 2 is 11 MB in RGBA), plus the passes' pictures, which shrink by four each
  level and are reused. They go with the surface, or when it is hidden for a second.

## 6. Without a GPU (pixman)

The same steps, on the CPU: the backdrop drawn into a picture, shrunk by box averages by a power
of two near the deviation over 2.5 (8 at scale 1, 16 at 2), blurred there with a small Gaussian
whose size makes up the rest of the 30 pt, enlarged back with bilinear sampling, saturated, and
cut to the corners, into the picture that is drawn.

Ruled: numbers first. `--material off` (and the control socket's `set_material`) turn it off on
any machine: clients are told 0 and draw opaque (an agent's desktop: nobody sees it).

If the real blur cannot hold a frame while a window moves, the coordinator prefers "the blur
frozen during the move, made again when it stops" to a blur of the wallpaper alone; each is
shown as a picture before one is chosen. MEASURE.

## 7. Measurements

`test/material-look.py`, on the remote build machine's software renderers (llvmpipe for OpenGL
ES, pixman), 2026-12-22, job 20261222-174728-ee54: a 1280x800 pt screen with a busy background
layer, a busy window, and a 560x380 pt window that is material over its whole surface, partly
over both. A frame's time to draw, median (p95), in ms:

| | llvmpipe, scale 1 | llvmpipe, scale 2 | pixman, scale 1 | pixman, scale 2 |
| --- | --- | --- | --- | --- |
| whole frame, material off | 3.3 (4.2) | 6.8 (7.3) | 1.3 (2.4) | 6.2 (7.5) |
| whole frame, the blur kept | 4.2 (7.2) | 9.5 (12.0) | 0.9 (1.0) | 5.6 (5.8) |
| whole frame, blurred again | 11.4 (16.7) | 23.2 (29.2) | 4.0 (4.3) | 20.0 (20.3) |
| one blur | 4.7 | 9.0 | 3.2 | 15.4 |
| frames while the window is dragged, blurred live | 8.6 (13.8) | 16.2 (20.5) | 4.3 (7.6) | 16.4 (17.0) |
| the same drag, the blur frozen while it moves | 5.0 (18.4) | 11.7 (18.9) | 0.5 (4.0) | 4.4 (4.9) |
| memory the blur holds | 3.1 MB | 12.2 MB | 2.5 MB | 10.0 MB |
| idle for 1 s | no frame, no blur | the same | the same | the same |

The machine is shared: the same figures moved by up to about 25% between three jobs (5, 6, 7 of
that afternoon); the order between columns and rows did not.

Read:

- The kept blur costs almost nothing; the cost is a blur made again, about the window's area in
  pixels: 3 to 5 ms at scale 1, 9 to 15 ms at scale 2.
- pixman holds a 60 Hz frame while a window is dragged at scale 1, live. At scale 2 it does not
  (p95 17 ms for one window); frozen while it moves, it does with room (under 5 ms).
- Proposal for pixman: live at scale 1; frozen while moving when one material's last blur took
  more than a quarter of a frame (4 ms), which today means scale 2. The pictures of both forms are
  in the job's output for the coordinator's choice (section 6).

Not measured here, to be arranged by the coordinator: a real GPU (integrated graphics), and a
slower CPU than the build machine's for pixman.

## 8. What a client can newly ask or learn (for the two outside readers)

- **Cost.** Per surface at most 16 rectangles, each corner radius at most 32 points. Only what is
  seen is blurred (computed from the compositor's own stacking, 4); a hidden or covered surface
  costs nothing. A surface fully transparent where it marks material is drawn the same: that is
  the bounded cost, not a way around it. A client can make the compositor blur again every frame
  only by changing what is behind its material, which it can do with its own other surfaces.
  So the bound is per frame and over every client together (blur.rs):
  - at most 32 materials blurred a frame (`BLURS_MAX`); more are drawn without, one log line;
  - at most two outputs' worth of area read and blurred a frame (`AREA_OUTPUTS`); past it a
    material keeps its last picture (moved with its box) or is drawn without, and is owed. The
    owed go first in the next frames, the longest owed first, as far as the budget goes. So a
    client that keeps changing what is behind its own materials, every frame, cannot keep
    another's blur from being served: an owed blur waits at most as many frames as the owed area
    ahead of it takes budgets. One blur always goes ahead, so a material larger than the budget
    still gets its picture;
  - at most four outputs' worth of pixels held in kept pictures, all materials together
    (`KEPT_OUTPUTS`, 64 MB at 2560x1600); past it the pictures of materials not in the frame go
    first, oldest first, then a material is drawn without. It then waits, asking for no frame,
    until a kept picture can give way (one not in a frame, or of a surface gone): materials past
    the bound cost no frames while nothing changes. Pictures not used for a second go.
  - So a hostile client costs at most about two full-output blurs a frame (on the build machine's
    software renderers at 2560x1600, extrapolated from section 7 by area: about 60 ms with OpenGL
    ES on llvmpipe, about 100 ms on pixman; on a GPU, not measured) and 64 MB, however many surfaces it makes. It slows other
    windows' material (their pictures may be a frame or more old), never their correctness.
  - Per-client quotas remain a later stage.
- **What it learns.** Whether the compositor blurs (the state event), which also tells that the
  machine draws on a GPU or not, or that the desktop turned it off. Nothing of the pixels behind:
  nothing is read back to any client. One indirect channel remains: when the backdrop changes,
  the frame takes longer, and a client measuring its frame callbacks could see the timing of
  changes behind it (not what they are). Accepted, as every compositor effect has it.
- **Numbers.** Coordinates are brought into ±65536 where they enter and sums are made wide, as
  for the shape; rectangles are clipped to the surface at use.
- **Lifetime.** The state is the surface's and goes with it; a request after the surface is gone
  is an error; a client gone takes its surfaces' state and pictures with it.

## 9. The framework's half

- `kit-backend-rune` asks for the material on the window's own surface and tells the app whether
  it is drawn; it is the only place that names the protocol, as `shape.rs` is for the shape.
- It needs the window's `wl_surface` from the renderer, which today gives only the display and the
  toplevel (`rune::wayland_toplevel`). A small patch exposes the surface too
  (`kit/patches/rune/proposed/wayland-surface.patch`), for the coordinator to land on the fork.
- What a developer writes names neither. Ruled: nothing new for developers; the users are the
  library's own window frame and, later, the root of a menu's own surface (T535). Built only once
  T061 is on `main`, on top of it.
- The names, as ruled (written on `kit/t530-material-app`):
  - `isWindowMaterial`, a boolean prop of the core's view vocabulary: "this element's background
    is the window's material". After each frame the backend tells the compositor the marked
    elements' rectangles as drawn (whole points, at most 16, radius 0: the compositor cuts them
    to the window's outline). The frame sets it on an app window's unified layout.
  - `translucent:`, a style variant at the rank of `dark:` and `inactive:` (a platform state the
    styles read): on when the compositor says it draws the blur. The chrome's class is
    `bg-chrome translucent:bg-material`: opaque by default, translucent only when the blur is
    there, so a compositor that does not offer it never shows a bare tint.
- The renderer accessor (`rune::wayland_surface()`, and a popup's, for T535) is one patch,
  checked against the renderer at the pin before the coordinator lands it on the fork; until
  the pin carries it, the app's branch builds against a patched copy (a temporary `[patch]`
  that never lands).

## 10. Open

- Whether the menu bar and dock (layer surfaces of the shell) take the same request: they can,
  being surfaces; the shell's pieces decide.
- The radius bound (32 points, as the shape's): a dock or a pill larger than 64 points high
  would need more.
