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
- Ruled for pixman: live or frozen, chosen as a move starts from the median of the window's
  last blurs against a quarter of a frame (`FREEZE_OVER_MS`, 4 ms), held for that grab. Job
  20261222-191426-5f91, a drag of 24 frames at pixman scale 2: forced live, 24 blurs (median 17.4
  ms a frame); forced frozen, 0 blurs (7.5 ms); the rule's own choice, frozen, 0 blurs (8.7 ms).

The match with the framework's own material (job 20261222-191426-5f91): flat blocks under a
560x380 pt window whose whole surface is the material, against the canvas entry "Material: the
compositor's match" (`kit/apps/prototypes/materials/compositorMatch.canvas.tsx`), both at scale 1.
The difference of each channel, 0 to 255, over the window inset by 30 pt (160,000 pixels):

| | mean | 99th percentile | worst |
| --- | --- | --- | --- |
| llvmpipe, light | 1.4 | 3 | 4 |
| llvmpipe, dark | 2.1 | 4 | 6 |
| pixman, light | 1.6 | 4 | 4 |
| pixman, dark | 2.2 | 5 | 6 |

- The blocks outside the window are the same to the pixel in both (0), so the two pictures line
  up.
- The band from the window's edge to the inset, its corners left out, is shown, not judged: mean
  1.4 to 2.2, worst 5 (llvmpipe) and 14 (pixman). The worst is where the blur reaches past the
  window's edge, which the two do differently (the compositor reads past the window; the
  framework, past the element).
- The bound proposed: mean at most 3, worst at most 8 over the inset. Why: each side rounds to 8
  bits three times (the blurred picture, the saturation, the tint over it): up to about 1.5 a
  side. The dual filter only approximates the framework's Gaussian of the same deviation: a few
  levels where the blocks' edges are blurred. Dark is the larger: its tint lets 24% of the blur
  through, against light's 20%, and the blur there is darker and more saturated.

Not measured here, to be arranged by the coordinator: a real GPU (integrated graphics), and a
slower CPU than the build machine's for pixman.

## 8. What a client can newly ask or learn (for the two outside readers)

- **Cost.** Per surface at most 16 rectangles, each corner radius from 0 to 32 points. Only what
  is seen is blurred (computed from the compositor's own stacking, 4); a hidden or covered surface
  costs nothing. A client can make the compositor blur again every frame only by changing what is
  behind its material, which it can do with its own other surfaces.
- **The bounds** are per output's pass and over every client together. After the readers' second
  look they are two pure functions, `src/schedule.rs`, and simulated frames over random scenes
  test them:
  - Who takes part (`taking_part`): at most 64 materials a frame (`PLANNED_MAX`), the shell's
    first, then the focused window's and its popups', then front to back. The others are drawn
    without: no picture, nothing owed, no frame asked, one log line. There is no rotation.
  - The frame's whole transition (`step`): from the state left by the frames before and what the
    renderer observed, the decisions (kept, blurred, owed, drawn without), which pictures go,
    whose damage changes and whether another frame is wanted. The prepass carries them out, back
    to front. A failed blur is an input of the next step.
  - At most 32 blurs a frame (`BLURS_MAX`) and two outputs' worth of area read (`AREA_OUTPUTS`),
    the oldest claim first and back to front within one, until either bound. One region is cut
    to its output, so the first always fits, and at least two of the oldest claims are served a
    frame: an owed material is blurred within 32 frames.
  - Room for pictures in the same order (`step`, before the order of claims): the seen
    materials' pictures counted by rank, then front to back, while within `KEPT_OUTPUTS`; the
    ones past it are drawn without. One drawn without for room stays so while the scene's order
    is the same, for up to a second (`ROOM_KEEP_MS`), so that another client's resizing does not
    make its blur flicker.
  - The limit accepted: at most 64 materials and at most four screens' worth of pictures seen
    at once, the shell's and the focused window's first in both, the ones furthest back drawn
    without. An app that puts 64 material surfaces, or four screens' worth, in front of another
    window denies that window its blur while they are in front, the shell's and the focused
    window's excepted. There is no fairness by app.
  - At most four outputs' worth of pixels held, the kept pictures and the passes' scratch
    together (`KEPT_OUTPUTS`, 64 MB at 2560x1600), counted as they are live through the frame:
    what goes is freed before the first blur, the blurs are made back to front, each new picture
    beside the old one it replaces, and an old picture that cannot be reused goes first. The
    unit model replays that order and checks the peak. An idle picture (of a material not drawn
    in the frame) gives way only to a blur that is then done. The scratch goes when no material
    is left; pictures not used for a second go.
  - At most 256 entries (four times `PLANNED_MAX`), the least recently seen first out; a picture
    is charged at least 16 KiB, whatever its pixels.
  - A picture keeps the place where it was made. Owed, or kept through a frozen move, it is drawn
    where the material is now and stays owed until it is made there. A material only idle or
    hidden keeps no claim.
  - Another frame is asked only while a material is owed, or when a picture behind a material
    changed and that one did not blur after it. A static scene asks none after a stated number
    of frames: stacked materials within the budget settle in 1, N stacked whole outputs in
    ceil(N / 2), each blurred once (the header of `schedule.rs` gives the general bound).
  - A blur that fails draws what was drawn before. One count: blurs failed in a row with none
    drawn between, anywhere. Three in a row turn the blur off (one window alone too), and the
    clients are told (state 0), said once a streak. A material failing while others are drawn
    is drawn without after three until its size or the scale changes; being hidden does not end
    that.
  - Once off, one blur of a material taking part is tried again after 10 s, the wait doubling at
    each failure up to 5 minutes. One that is drawn turns the blur on; the clients are told after
    a whole frame with none failing. The wait goes back to 10 s only after the blur has stayed
    on as long as the wait it served, so each of on and off is told at most once a wait.
  - Drawing what is behind (other clients' content, which an unreadable shm buffer can fail on
    pixman) failing is not the blur's failure: it counts toward neither. The material is not
    blurred that frame and is wanted again in the next, inside the same bounds.
  - Every rectangle list made from a client's stops past 64 pieces; what is behind a material
    is recorded as its first 256 elements and a fingerprint of the rest. A material's place may
    lie past the output; the damage it adds is clipped to the output.
  - Accepted: a client in front of a material can change what is seen of it each frame by
    moving an opaque surface over it. It costs no blur, and any window in front can do as much.
  - Binding the managers many times costs more than their count, as binding wl_compositor does
    (task T582, the compositor's or the library's); the check judges what this global adds.
  - Pixman's frozen pictures are only for a move by the compositor's own grab, set where the
    scene is built: a client that moves its own rectangles is blurred again, within the bounds.
    A frozen drag held still asks for no frame; the grab's end asks one.
  - So a hostile client costs at most about two full-output blurs a frame (on the build
    machine's software renderers at 2560x1600, extrapolated from section 7 by area: about 60 ms
    with OpenGL ES on llvmpipe, about 100 ms on pixman; on a GPU, not measured) and 64 MB, however
    many surfaces it makes. It slows other windows' material (their pictures may be some frames
    old), never their correctness.
- **Coverage.** Where parts or the window's outline meet, each pixel is covered once: its share
  is o·(1 − Π(1 − cᵢ)): the parts' coverages joined, then cut by the outline's, on both painters
  (on OpenGL ES every part in one pass at the edges, at most 16). Straight edges
  sit on whole pixels (`frames::edge`), so parts side by side show no seam. Where the share is 1
  the material is drawn opaque and claims those pixels; the curves are drawn blended.
- **What it learns.** Whether the compositor offers the blur (the state event), which also tells
  that the machine draws on a GPU or not, or that the desktop turned it off. Offered is not drawn
  in every frame (past the bounds a part is the tint over what is behind, for a time). Nothing of
  the pixels behind: nothing is read back to any client, and the passes have no branch on a
  pixel's value: no pixel and no color reaches it. What remains is timing: from its own frames'
  timing a client can tell when something behind it changes, roughly where (which of its
  materials are blurred again), and how much of it is covered by windows in front, and the
  others' activity through the shared bounds (not what they show). It is larger on the cpu
  painter, where a blur takes milliseconds. Accepted, as every compositor effect has it.
- **Stacking.** A material in front of another blurs the other's picture of the frame before:
  a frame late when the one behind changes, and that frame is asked for. A material in front does
  not yet hide what is behind it from the one behind (its opaque part is known only once it is
  decided): the one behind is blurred whole, a cost within the bounds.
- **Numbers.** Coordinates are brought into ±65536 where they enter and sums are made wide, as
  for the shape; rectangles are clipped to the surface at use.
- **Lifetime.** The state is the surface's and goes with it; a request after the surface is gone
  is an error; a client gone takes its surfaces' state and pictures with it.

## 9. The framework's half

- `kit-backend-rune` asks for the material on the window's own surface and tells the app whether
  it is drawn; it is the only place that names the protocol, as `shape.rs` is for the shape.
- It needs the window's `wl_surface` from the renderer: `wayland-surface.patch`, now on the fork
  and in the pin (tag `pin-2026-12-22m`).
- The window opens transparent on our compositor: the renderer's window is opaque by default (an
  opaque region over the whole window and an opaque buffer), which hides the material behind it.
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

## 10. Open

- Whether the menu bar and dock (layer surfaces of the shell) take the same request: they can,
  being surfaces; the shell's pieces decide.
- The radius bound (32 points, as the shape's): a dock or a pill larger than 64 points high
  would need more.
