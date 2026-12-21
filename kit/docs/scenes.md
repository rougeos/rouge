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
| `seed` | 0 | Another arrangement of the same dust. |

A number not in the table is ignored; a number out of range is clamped.

### `gold`

Gold flakes in three dimensions, tumbling as they drift, most of them in a river across the
middle of the picture; a face that turns toward the light flares, near white, and a small bloom
of our own spreads it. A fan of four soft rays from above the upper left wanders in angle and
strength and shimmers along its length; a flake brightens as it crosses one. The ground is a
deep warm dark. Designed for the lock screen (T232); the dust's tone curve, dither and
half-float target are kept.

It takes the dust's numbers (`red`, `green`, `blue` default 0.86, 0.67, 0.38; `density` from
6,000 to 30,000 flakes) and these:

| Number | Default | What it does |
| --- | --- | --- |
| `rays` | 1 | The rays' strength: 0 none, 3 at most. |
| `shine` | 1 | How much the flakes flare: 0 matte, 3 at most. |
| `layer` | 0 | Around a shape (below): 0 the whole scene, 1 what lies deeper than the shape (under it), 2 what lies nearer (over it). |
| `depth` | 2.6 | The shape's depth in the scene, in the scene's units (the camera's focal plane drifts around 3). |
| `enter` | absent | Present (1): the sign-in move runs, from the first frame that has it. |
| `enterLength` | 0.7 | The move's length in seconds. |
| `travel` | 1 | How far the camera moves forward; 0 not at all. |
| `enterAt` | absent | The move held at this point of it, 0 to 1 (previews, the canvas's "hold at"). |

### A scene around text: `shape`

`SceneView`'s `shapeOf` (the element's `shape`) names another element by its id (`testID`); the
gold then takes that element's shape (the lock screen's clock: its time). The named element stays
an ordinary element, drawn by the interface, in the accessibility tree and legible; the scene only
reads its shape:

- the backend marks the named element's instances; each frame the compositor finds them in the
  frame, and when their glyphs or place change (another minute) it repaints that element alone,
  with the renderer's own subtree painting, into a mask of its own, and blurs the mask at a
  quarter of its size into a soft field. Between changes this costs nothing;
- the flakes near the shape's `depth` are pushed down the field's slope, so the flow parts around
  the letters, and catch light from it; the rays are shadowed by it, marched toward the light;
- to have flakes in front of the text and behind it, the scene is two elements: one with
  `layer: 1` under the text, and one with `layer: 2` after it in paint order. The front one only
  adds light, near the shape only, and is held off the shape's own pixels (at most a fifth of a
  flake's light over a letter), so that a flake in front never hides more than a small part of a
  digit.

```tsx
<SceneView name="gold" params={{ layer: 1 }} shapeOf="lock-time" />
<Clock testID="lock-time" />
<SceneView name="gold" params={{ layer: 2 }} shapeOf="lock-time" />
```

Without a GPU each part has its plain form (below, "Without a GPU"): the back layer is the
ground's color, the front layer nothing, the text as it always is.

### Signing in

`enter` starts a move of the camera forward through the flakes, in closed form of the time since
its first frame (the interface sends one commit, no frame-by-frame work): eased in and out over
`enterLength`, `travel` scene units at 1, the near flakes growing, blurring and streaking outward
as they pass, those reached gone. The fade of the screen that holds the scene is the renderer's
own (an opacity on a spring); the scene honors a fading ancestor's opacity. Reduced motion: no
`enter`, the fade alone. Without a GPU: the plain form and the fade.

### `liquid`

A pill that comes out of a bar above it like a drop leaving a surface, and goes back into it: the
system change overlay on the desktop with the black menu bar (T226, `apps/prototypes/desktop/liquidOverlay.tsx`). The element is placed with its top at the bar's top; the scene draws, in one
color, only what lies below the bar's lower edge: the pill, and the bar's edge where the pill pulls
it. The bar itself, and anything in it, is the interface's.

The outline is a distance field: the bar's edge (a line, dipped where the pill goes back in) and
the pill (a rectangle whose ends are the superellipse `corner-continuous` draws on a pill, exponent
2^1.1, so its curvature is continuous) joined by a polynomial smooth minimum whose radius is wide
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
