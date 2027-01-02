# Scenes

A scene is a moving picture drawn on the GPU by the framework's own code: a lock screen's or a
wallpaper's background, later a visualizer or a full-screen scene of the agent mode. It is an
element of ours (kind `scene`), laid out, clipped, faded and covered by the interface like any
other, and drawn in its place. It takes no input and is not in the accessibility tree.

```tsx
import { SceneView } from "@rouge-kit/react";

<SceneView name="dust" params={{ red: 0.23, green: 0.44, blue: 0.82, density: 0.5 }} />
```

`SceneView` fills its parent; put it in a box of the size wanted. The raw element is
`<scene scene="dust" params={...} />`.

What a developer writes names no renderer: a scene by name, and numbers by name. The scenes are
built in; there is no interface yet for an app's own GPU code (below).

## The scenes

### `dust`

Grains of dust in three dimensions drifting on a slow wind and swirling in a smooth flow, seen
through a camera with depth of field, lit by a soft shaft of light; tone-mapped and dithered so
that its dark gradients do not band. The middle of the picture, from the top to near the bottom,
is held back (the grains at 38%, the light at 60%), so that text set there stays calm: a clock,
names, a field. Designed for the lock screen (T223).

| Number | Default | What it does |
| --- | --- | --- |
| `red`, `green`, `blue` | 0.36, 0.42, 0.78 | The color, sRGB components from 0 to 1. |
| `dark` | 1 | 1: the dark appearance; 0: the light one (the background a little lighter; still dark enough for white text). |
| `density` | 0.5 | From 0 (3,000 grains) to 1 (26,000). |
| `speed` | 1 | The pace; 0 is still. |
| `focus` | 1 | Depth of field: 0 is all in focus, 2 twice the designed blur. |
| `brightness` | 1 | The light of the grains and the shaft. |
| `time` | absent | Present: a still picture at this moment of the scene, in seconds (for a frozen entry, reduced motion, a battery). Absent: moving. |
| `hold` | 0 | 1: it stands where it is, and goes on from there once this is 0 again (a lock screen nobody touches). It costs what a still costs. |
| `sharedClock` | 0 | 1: its time is the computer's clock (boot time), not the window's, so two programs have the same moment. Held, it stands where it last moved; one that never moved is at one fixed moment. |
| `seed` | 0 | Another arrangement of the same dust. |

A number not in the table is ignored; a number out of range is clamped.

### `gold`

Flakes of metal in three dimensions, tumbling as they drift, most of them in a river across the
middle of the picture, in dusty air lit by one light (T232). The light comes from beyond the top
of the picture, toward its left, and behind the scene; something between it and the scene (a
window's frame, leaves) lets it through in gaps, so it falls in shafts. The same light decides
everything lit in the scene: the shafts in the air, which flakes are lit and which of those flare,
and the light on a shape (below). The palette follows the color given: the metal, the light, the
flares, the ground and an accent are worked out from its hue in Oklab, so that every color gives a
flake of metal in that hue, flares near white and a ground that is neither muddy nor bright. The
dust's tone curve, dither and half-float target are kept.

- **The light.** One direction toward the light, swaying by a few degrees over minutes. A place in
  the scene is projected along the light onto the light's own plane, and an occluder's pattern
  there says how much light reaches it (0 to 1): every point on one line of light has the same
  answer, so a shaft is a straight tube in space, and the tubes, parallel in the scene, open out on
  the screen from the light's point above the top edge as sunlight does in perspective. The
  shafts in the air are that pattern integrated along each view ray at a quarter of the size (36
  steps even in the logarithm of the depth, jittered and then blurred; the pattern of the shafts
  and of the beam is the same all along a ray, so it is read once a ray and only the distance is
  summed, while the leaves' is read at each step), weighted by forward
  scattering (Henyey-Greenstein, g = 0.6, so the air is brightest looking toward the light), a
  little denser mist near the floor, and a fade with distance.
- **The flakes.** A flake's light is the occluder's answer at its own place: lit in a shaft, dim
  in the shadow between. It flares when its tumbling face's normal comes near the half-way between
  the light and the eye, only in the light. A small bloom of our own (the flakes' target averaged to
  a quarter above a threshold, a flare held to a ceiling there so that its glow is round, blurred in
  two passes) spreads the flares.
- **Depth.** Three bands, as the reference has them. Near the lens, twelve motes (0.3 to 1.05
  units away) drawn through a wide aperture as large faint discs of a lens's blur (flat, a
  slightly brighter rim, a soft edge, a fringe of color on the largest), each in its own band of
  the picture's height, crossing it faster by parallax, each seen for about a third of a cycle of
  16 to 30 s and fading in and out over a few seconds. The mid field, around the shape's depth, in
  focus (the focal plane drifts a little around it). The far field small and dim, lifted a
  little so that it still reads as points of light.

It takes the dust's numbers (`red`, `green`, `blue` default 0.86, 0.67, 0.38; `density` from
6,000 to 30,000 flakes) and these:

| Number | Default | What it does |
| --- | --- | --- |
| `rays` | 1 | The light's strength in the shafts and on the flakes: 0 none, 3 at most. |
| `light` | 0 | What the light passes through: 0 broad shafts (a window's frame), 1 many fine shafts (leaves), 2 one wide beam. |
| `shine` | 1 | How much the flakes flare: 0 matte, 3 at most. |
| `layer` | 0 | Around a shape (below): 0 the whole scene, 1 what lies deeper than the shape (under it), 2 what lies nearer, and the shape itself (over it). |
| `depth` | 2.6 | The shape's depth in the scene, in the scene's units. |
| `only` | 0 | One band of depth alone, for showing them apart: 1 the motes near the lens, 2 the mid field, 3 the far field. |
| `enter` | absent | Present (1): the sign-in move runs, from the first frame that has it. |
| `enterLength` | 0.7 | The move's length in seconds. |
| `travel` | 1 | How far the camera moves forward; 0 not at all. |
| `enterAt` | absent | The move held at this point of it, 0 to 1 (previews, the canvas's "hold at"). |
| `enterReverse` | 0 | 1: the move runs backward, from the end to the camera at rest (locking, T310). |
| `enterX1`, `enterY1`, `enterX2`, `enterY2` | absent | The move's curve, a CSS `cubic-bezier`, so that the flight follows the interface's own move exactly (T310); all four or none. Without them, a smoothstep. |
| `lensFade` | 0 | Over how deep a band in front of the lens, in scene units, a flake fades as the camera reaches it or leaves it, instead of going or coming back at once; full again by its own depth at rest, so the end of the move changes nothing. The lock screen gives 1.2 when locking, where the camera goes back and the flakes it had passed come back near the lens at the end (T310). |
| `streak` | 1 | How much a near flake streaks outward as the camera passes it: 1 as first designed, 0 none (the flake keeps its shape and only grows), 2 at most. |
| `timeIn` | 0 | How long the shape takes to come in, in seconds, from the first frame that has it (the lock screen's time as somebody wakes the screen); 0: at once. An `enter-fade` on the element does not reach the scene's drawing of it. |
| `timeBlur` | 0 | How much the shape blurs at the end of the move, in points, so that it blurs with the interface around it (the interface's own blur does not reach the scene's drawing of it). |
| `cornerRadius` | 0 | The screen's corner radius in points: the scene rounds its own corners (the renderer clips a scene to its element's rectangle only, so a rounded screen around it would show it in the corners). |
| `veil` | 0 | Black over the picture, clear in the middle and this dark (0 to 1) at the top and the bottom, for text over it. Give it here and not as an interface gradient over the scene: a gradient of three stops over a whole screen costs more GPU time than the scene itself. |
| `colorLength` | 0.6 | How long a change of the color takes, in seconds: the palette eases from the color shown to the new one (a change of person); 0 at once. |
| `timeTint` | 0.28 | The shape's face, from the light's color (0) toward the metal's (1). |
| `timeShade` | 0.3 | The shape's light where no shaft reaches it. |
| `timeLight` | 0.95 | What a shaft adds to the shape's light. |
| `timeGlow` | 0.6 | How much of the flakes' glow the shape takes. |
| `timeContrast` | 4.5 | The least contrast the shape is held at against what is behind it, as a ratio (1 to 7). |

### A scene around text: `shape`

`SceneView`'s `shapeOf` (the element's `shape`) names another element by its id (`testID`); the
gold then draws that element's text as a surface standing in the scene (the lock screen's clock:
its time). Nothing in the scene moves differently for it: the flakes' paths are the same with the
shape and without it (a unit test compares every number the flakes read; stills with and without
the clock differ only inside the clock's box).

- The backend marks the named element's instances; each frame the compositor finds them in the
  frame, and when their glyphs or place change (another minute) it repaints that element alone,
  with the renderer's own subtree painting, into a mask of its own. Between changes this costs
  nothing.
- The scene is two elements: one with `layer: 1` under the text, drawing what lies deeper than
  `depth`, and one with `layer: 2` after it in paint order, drawing the shape and what lies nearer
  than it. The front layer draws the shape from the mask as an opaque surface at `depth`: its light
  is the occluder's answer at each of its points (brighter where a shaft falls across it, dimmer in
  the shadow between), tinted by the palette, with a rim on the edges that face the light and a
  little of the flakes' glow; then the flakes and the air nearer than it over it, really in front.
- Legibility is held per pixel: the surface is brightened where needed to keep 4.5:1 against what
  is behind it, counted as the ground, the shafts, and the flakes lit in them as half as much light
  again (the front layer cannot see the back layer's flakes).
- The mask is the named element's box: what its text draws outside the box is not in it. A text
  that moves beyond its line (the animated number's roll) needs a box that reaches as far, with no
  room taken in the layout (the lock screen's time: padding of a line above and below, taken back
  by negative margins). The digits' own blur is not in the mask.
- For that frame only, the interface's own glyphs of the named element are left out of the frame
  (the backend hands the renderer a copy of the frame's instances with that element's fill and
  border cleared). The element stays laid out by the interface and in the accessibility tree with
  its text; its font and size are the mask's.

```tsx
<SceneView name="gold" params={{ layer: 1 }} shapeOf="lock-time" />
<Clock testID="lock-time" />
<SceneView name="gold" params={{ layer: 2 }} shapeOf="lock-time" />
```

Without a GPU each part has its plain form (below, "Without a GPU"): the back layer is the
ground's color, the front layer nothing, and the text is drawn by the interface as it always is.
With reduced motion (the `time` number), the scene is still and the text is still drawn by the
front layer, lit as at that moment.

### Signing in

`enter` starts a move of the camera forward through the flakes, in closed form of the time since
its first frame (the interface sends one commit, no frame-by-frame work): eased in and out over
`enterLength` (or on the curve `enterX1` to `enterY2` give), `travel` scene units at 1, the near
flakes growing, blurring and streaking outward as they pass (as much as `streak` says), those
reached gone. With `enterReverse` it runs backward. Changed while the camera is on its way, it
turns round where it is, and takes the share of `enterLength` that is left of the way. The lock screen (T310) gives the interface's
own curve, 0.5, 0, 0.1, 1 over 1 s, a travel of 1.6 and no streak. When the screen locks again it
runs the move backward on a curve of its own with a longer landing, 0.2, 0, 0, 1: the interface is
in place after 1.2 s, and the flakes glide on for 3 s in all. The fade of the screen that holds the scene is the renderer's
own (an opacity on a spring); the scene honors a fading ancestor's opacity. Reduced motion: no
`enter`, the fade alone. Without a GPU: the plain form and the fade.

### `liquid`

A pill that comes out of a bar above it like a drop leaving a surface, and goes back into it: the
system change overlay on the desktop with the black menu bar (T226, `apps/prototypes/desktop/liquidOverlay.tsx`). The element is placed with its top at the bar's top; the scene draws, in one
color, only what lies below the bar's lower edge: the pill, and the bar's edge where the pill pulls
it. The bar itself, and anything in it, is the interface's.

The outline is a distance field: the bar's edge (a line, dipped where the pill goes back in) and
the pill (a rectangle whose ends are the bar's black pills', `corner-smoothing-bar-pill`: each
runs 1.25 times the half height along the long edge and leaves it with exponent 2.5, read from the
same theme value as the element's, so its curvature is continuous; T347) joined by a polynomial smooth minimum whose radius is wide
only near the middle, so they are one surface with a neck there and nowhere else
(`crates/backend-rune/src/scene/liquid.wgsl`), antialiased from the distance. Once the neck is gone
the outline is the pill's own. The motion is worked out each frame from the time alone
(`crates/core/src/liquid.rs`, with tests): the way out is a quartic ease-out whose speed and
acceleration fade to nothing at the end, so the pill comes to rest with no settle or step (a test
reads its place frame by frame at 60 and 120 Hz and requires each step to be no larger than the
one before, down to nothing); the neck's width goes as the time left to its break to the power
2/3, as a liquid's under surface tension, and what is left of it is drawn back before the end; the
way back is an ease-in-out, and the bar's edge swells once where the pill went in and eases flat.
Time counts from when the element first draws, and again from when `shown` changes.

**The pill is an element of the interface.** Name it with `shapeOf` (its `testID`), as the gold
names its clock: an ordinary box, usually `rounded-full corner-continuous` and holding content,
laid out at the pill's place at rest. The scene moves it: from the frame the scene element is
built, and every frame while it moves, it publishes the pill's offset from that place (points,
down; negative while it is inside the bar) as the shared value of the same name, which the pill
follows with an ordinary binding, `bind={[{ p: "y", src: id, i: [0, 1], o: [0, 1], extend: true }]}`
(docs/protocol.md, "Bindings on the drawing thread"). So content inside the pill travels with it
and is clipped by its shape, and the interface does nothing per frame. The scene finds where the
frame draws the pill (its instances are marked, as the gold's clock's) and draws only what lies
around it: the neck, the fillets and the bar's edge, joined to the pill at that place, so the two
are never a frame apart. To keep the content out of the bar, put the pill in a box that clips at
the bar's edge (`apps/prototypes/desktop/liquidOverlay.tsx`). Without a shape the scene draws the
pill itself.

| Number | Default | What it does |
| --- | --- | --- |
| `bar` | 28 | The bar's height, points from the element's top. |
| `width`, `height` | 232, 44 | The pill's size, points. |
| `gap` | 8 | The pill's top below the bar's edge at rest, points. |
| `neck` | 10 | The smoothing radius at the middle beyond the edges' own 6 pt fillet: how wide the neck is. |
| `stretch` | 0 | How far the neck carries the pill past its place before it breaks, points; it eases back after. |
| `duration` | 0.4 | Coming out, seconds. |
| `separate` | 0.6 | When the neck breaks, as a share of `duration`. |
| `backDuration` | 0.32 | Going back, seconds. |
| `shown` | 1 | 1: coming out, or at rest; 0: going back, then nothing. |
| `at` | absent | Present: held still at this share of the current motion (0 to 1). |
| `red`, `green`, `blue`, `opacity` | 0, 0, 0, 1 | The color, sRGB components; the bar's black by default. |

Its plain form (below, "Without a GPU"): with a shape, nothing, and nothing is published, so the
interface's pill stays at its place at rest; without one, the pill at rest while `shown`, an
ordinary box with continuous corners in its color; nothing while going back or gone.

### The gallery

Backgrounds to pick the lock screen's from (T3174): `aurora`, `mesh-gradient`, `grain-gradient`,
`smoke-ring`, `cloudsea`, `dunes`, `windowlight`, `fluted`. Each is one fragment shader worked out
for every point, drawn straight into the interface's pass (`scene/gallery.rs`); the three of
landscapes (`cloudsea`, `dunes`, `windowlight`) draw their still layer once for a size and
appearance. Before each, `scene/gallery/common.wgsl` keeps white text readable (the middle of the
picture is held to a luminance that gives white a contrast of 3.4), draws the veil, dithers and
rounds the corners. They are ported from other projects under their own licenses
(`scene/gallery/NOTICE`). The ones that are not picked are to be removed.

| Number | Default | What it does |
| --- | --- | --- |
| `speed` | 1 | The pace; 0 is still. |
| `time` | absent | Present: a still picture at this moment, in seconds. |
| `hold` | 0 | 1: it stands where it is. |
| `sharedClock` | 0 | 1: its time is the computer's clock. |
| `dark` | 1 | 1: the dark appearance's colors; 0: the light one's. |
| `cornerRadius`, `veil` | 0 | As the gold's. |

Without a GPU: the background's first color, flat.

## How a scene is drawn

The backend draws a scene element as an effect slot of the renderer (`crates/backend-rune/src/scene.rs`).
Every frame that has one, the renderer hands our compositor its GPU device, queue and command
encoder. Before the interface's pass, each scene is drawn into a float target (`Rgba16Float`) of
exactly its element's size in device pixels; in the interface's pass, at the element's place in
paint order, that target is composed into the frame (tone curve, the frame's encoding, dither).
What the interface draws above the element covers it; a clip, rounded corners or a fading
ancestor apply as to any element.

- **Frames.** While a scene is visible and moving, the compositor asks for frames at the
  display's rate; no view runs for them and the interface does no work. A frame without a scene
  is the renderer's own pass, unchanged (and may redraw only what changed).
- **Time.** A scene's motion is a function of time, never of the frame count: a slow frame does
  not slow it, and any moment can be drawn on its own (the `time` number). Time is counted from
  when the first moving scene appeared, so that it stays small enough for exact arithmetic in the
  shaders; after about a day of uninterrupted motion its finest steps would begin to coarsen.
- **Measuring.** With `KIT_SCENE_TIMES=1` in the environment, the backend prints when each pass of
  the scenes starts and ends on the GPU, on standard error: medians of 60 frames, in milliseconds
  from the first pass's start (`crates/backend-rune/src/scene/times.rs`). The GPU runs passes side
  by side, so one pass's length is not its cost: compare the ends. The last, `ui`, ends when the
  interface and the scenes' composes are drawn. The GPU also slows its clock when it has time to
  spare, so two small numbers compare less well than two large ones. `KIT_SCENE_TIMES=each` prints
  every frame instead, for a move whose frames differ from each other. Without the variable nothing
  is recorded.
- **Stopping.** A scene that is not drawn costs nothing: an element removed, a window hidden or
  asleep. Reduced motion and running on battery are the app's to apply (the `time` number gives the
  still); the lock screen's rules are in `design/lock-screen.md`.

## Without a GPU

Where there is no GPU, or only a software one (a virtual machine's or a build machine's GL), a
scene never changes how the window is drawn. Its element is built as an ordinary box with the
scene's plain form, not as an effect slot, so nothing asks the renderer for a GPU and the window
stays on the painter it has (the CPU painter there). Drawing on the CPU is a required fallback and
the fast path where there is no real GPU (in a VM the CPU painter scrolled at 36 frames a second,
the software GPU paths at 12 to 17), so a decoration must not move a whole window onto a software
GPU; and Linux checks stay on one painter from the first frame to the last.

Each scene declares its plain form in one place, `plain` in `crates/backend-rune/src/scene.rs`:

| Scene | Plain form |
| --- | --- |
| `dust` | A flat color near the scene's own. |
| `liquid` | With a shape, nothing (the interface's pill stays at rest); without one, the pill at rest while `shown`, in its color; nothing otherwise. |
| `gold` | Its ground's color; the front layer over a shape (`layer: 2`), nothing, so the shape (the clock) is as it always is; the sign-in move, nothing (the screen around it fades as it does anyway). |

Whether scenes are drawn is learnt once for the process, from the adapter of the first frame the
renderer draws on a GPU; until then scene elements are plain, and when a real GPU is found the view
is built again with them as effect slots. So on a machine with a GPU the first frame of the first
window shows the plain forms, and the scenes from the next. Pictures taken on Linux show the plain
forms; a scene's look is checked by its unit tests and on the macOS test machine's GPU.

## Adding a scene, and apps' own GPU code

A new built-in scene is a WGSL file beside `dust.wgsl` and a case in `scene.rs` (its numbers, its
passes); a scene with passes of its own keeps them in a module of its own (`scene/gold.rs`). Its shaders are compiled for Metal at run time; there is no Metal version to write.

Apps drawing with their own GPU code is not decided. The ways it could go, for the record:

1. Built-in scenes only, chosen by name (today).
2. An app ships its own WGSL with a fixed shape (one fragment shader over the element, numbers and
   a clock in), drawn by the same compositor: small, safe to validate, enough for most effects.
3. An app gets a GPU device and draws into a texture the element shows, through an interface of
   ours that names no renderer: the most power, and the most to keep stable.
