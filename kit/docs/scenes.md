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

A window draws scenes only when it asks to: `launch({ scenes: true })`, or `KIT_SCENES=on`. The
canvas asks. Elsewhere a scene is a flat color near its own, and the window says so once. The
reason is cost: a window that can draw scenes takes a slower path through the renderer on every
frame, scene or not (on a software GPU at 1920x1080, the light bands took 3.4 ms to encode a
frame against 1.4 to 1.7 ms without).

## The scenes

### `dust`

Grains of dust in three dimensions drifting on a slow wind and swirling in a smooth flow, seen
through a camera with depth of field, lit by a soft shaft of light; tone-mapped and dithered so
that its dark gradients do not band. Designed for the lock screen (T223).

| Number | Default | What it does |
| --- | --- | --- |
| `red`, `green`, `blue` | 0.36, 0.42, 0.78 | The color, sRGB components from 0 to 1. |
| `dark` | 1 | 1: the dark appearance; 0: the light one (the background a little lighter; still dark enough for white text). |
| `density` | 0.5 | From 0 (4,000 grains) to 1 (36,000). |
| `speed` | 1 | The pace; 0 is still. |
| `focus` | 1 | Depth of field: 0 is all in focus, 2 twice the designed blur. |
| `brightness` | 1 | The light of the grains and the shaft. |
| `time` | absent | Present: a still picture at this moment of the scene, in seconds (for a frozen entry, reduced motion, a battery). Absent: moving. |
| `seed` | 0 | Another arrangement of the same dust. |

A number not in the table is ignored; a number out of range is clamped.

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
passes). Its shaders are compiled for Metal at run time; there is no Metal version to write.

Apps drawing with their own GPU code is not decided. The ways it could go, for the record:

1. Built-in scenes only, chosen by name (today).
2. An app ships its own WGSL with a fixed shape (one fragment shader over the element, numbers and
   a clock in), drawn by the same compositor: small, safe to validate, enough for most effects.
3. An app gets a GPU device and draws into a texture the element shows, through an interface of
   ours that names no renderer: the most power, and the most to keep stable.
