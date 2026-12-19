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

Without a GPU each part has a plain form: the back layer is the ground's color, the front layer
nothing, the text as it always is.

### Signing in

`enter` starts a move of the camera forward through the flakes, in closed form of the time since
its first frame (the interface sends one commit, no frame-by-frame work): eased in and out over
`enterLength`, `travel` scene units at 1, the near flakes growing, blurring and streaking outward
as they pass, those reached gone. The fade of the screen that holds the scene is the renderer's
own (an opacity on a spring); the scene honors a fading ancestor's opacity. Reduced motion: no
`enter`, the fade alone. Without a GPU: the plain form and the fade.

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
- **No GPU.** On a software adapter (a virtual machine's or a build machine's GL) a scene draws one
  still picture of itself and asks for no further frames: it never makes a processor do a GPU's
  work. The CPU painter, which draws no scene, fills the element with a flat color near the
  scene's own.
- **Stopping.** A scene that is not drawn costs nothing: an element removed, a window hidden or
  asleep. Reduced motion and running on battery are the app's to apply (the `time` number gives the
  still); the lock screen's rules are in `design/lock-screen.md`.

## Adding a scene, and apps' own GPU code

A new built-in scene is a WGSL file beside `dust.wgsl` and a case in `scene.rs` (its numbers, its
passes); a scene with passes of its own keeps them in a module of its own (`scene/gold.rs`). Its shaders are compiled for Metal at run time; there is no Metal version to write.

Apps drawing with their own GPU code is not decided. The ways it could go, for the record:

1. Built-in scenes only, chosen by name (today).
2. An app ships its own WGSL with a fixed shape (one fragment shader over the element, numbers and
   a clock in), drawn by the same compositor: small, safe to validate, enough for most effects.
3. An app gets a GPU device and draws into a texture the element shows, through an interface of
   ours that names no renderer: the most power, and the most to keep stable.
