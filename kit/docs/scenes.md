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

### `liquid`

A pill that comes out of a bar above it like a drop leaving a surface, and goes back into it: the
system change overlay on the desktop with the black menu bar (T226, `apps/prototypes/desktop/liquidOverlay.tsx`). The element is placed with its top at the bar's top; the scene draws, in one
color, only what lies below the bar's lower edge: the pill, and the bar's edge where the pill pulls
it. The bar itself, and anything in it, is the interface's.

The outline is a distance field: the bar's edge (a line, dipped where it is pulled) and the pill (a
stadium, its top lifted where it is pulled) joined by a polynomial smooth minimum whose radius is
wide only near the middle, so they are one surface with a neck there and nowhere else
(`crates/backend-rune/src/scene/liquid.wgsl`), antialiased from the distance. The motion is worked
out each frame from the time alone (`liquid.rs`, with tests): the neck's width goes as the time
left to its break to the power 2/3, as a liquid's under surface tension; after the break the pill
and the pulled ends settle on damped springs, and the last sixth of the duration eases what is left
of them into the rest exactly. Time counts from when the element first draws, and again from when
`shown` changes.

| Number | Default | What it does |
| --- | --- | --- |
| `bar` | 28 | The bar's height, points from the element's top. |
| `width`, `height` | 232, 44 | The pill's size, points. |
| `gap` | 8 | The pill's top below the bar's edge at rest, points. |
| `neck` | 10 | The smoothing radius at the middle beyond the edges' own 6 pt fillet: how wide the neck is. |
| `stretch` | 14 | How far the neck carries the pill past its place before it breaks, points. |
| `duration` | 0.72 | Coming out, seconds. |
| `separate` | 0.45 | When the neck breaks, as a share of `duration`. |
| `backDuration` | 0.5 | Going back, seconds (its first 0.1 s holds still while content fades). |
| `shown` | 1 | 1: coming out, or at rest; 0: going back, then nothing. |
| `at` | absent | Present: held still at this share of the current motion (0 to 1). |
| `red`, `green`, `blue`, `opacity` | 0, 0, 0, 1 | The color, sRGB components; the bar's black by default. |

Its plain form (below, "Without a GPU"): the pill at rest while `shown`, an ordinary rounded box in
its color; nothing while going back or gone.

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
| `liquid` | The pill at rest while `shown`, in its color; nothing otherwise. |

Whether scenes are drawn is learnt once for the process, from the adapter of the first frame the
renderer draws on a GPU; until then scene elements are plain, and when a real GPU is found the view
is built again with them as effect slots. So on a machine with a GPU the first frame of the first
window shows the plain forms, and the scenes from the next. Pictures taken on Linux show the plain
forms; a scene's look is checked by its unit tests and on the macOS test machine's GPU.

## Adding a scene, and apps' own GPU code

A new built-in scene is a WGSL file beside `dust.wgsl` and a case in `scene.rs` (its numbers, its
passes). Its shaders are compiled for Metal at run time; there is no Metal version to write.

Apps drawing with their own GPU code is not decided. The ways it could go, for the record:

1. Built-in scenes only, chosen by name (today).
2. An app ships its own WGSL with a fixed shape (one fragment shader over the element, numbers and
   a clock in), drawn by the same compositor: small, safe to validate, enough for most effects.
3. An app gets a GPU device and draws into a texture the element shows, through an interface of
   ours that names no renderer: the most power, and the most to keep stable.
