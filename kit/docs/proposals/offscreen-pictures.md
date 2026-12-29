# Off-screen pictures and the painter (T258)

**State: built** (T258). How it works now is in [pictures.md](../pictures.md) and
[painter.md](../painter.md).

Kept for its reasons. It follows the compositor's "Stage 2 in detail"
(`desktop/compositor/docs/window-frames.md`) and its protocol, `rouge_painter_v1`
(`desktop/compositor/protocols/rouge-painter-v1.xml`). The points marked **open** were not settled by
reading alone; each says how it will be settled.

## What a developer writes

```tsx
import { renderPicture, painter } from "@rouge/kit";

// One picture: a tree at a size in points, a scale and an appearance.
const p = await renderPicture(<Title text="Documents" isActive />, {
  width: 1024, height: 64, scale: 2, appearance: "light",
});
p.width; p.height;   // device pixels: 2048 x 128
p.pixels;            // Uint8Array, premultiplied, 4 bytes a pixel (B, G, R, A, as argb8888 in memory)
p.release();         // optional: memory is freed with the object otherwise

// The painter: the framework answers the compositor; the app only maps a request to a tree.
painter.serve("rouge", request => {
  switch (request.kind) {
    case "title": return <Title text={request.text} isActive={request.state === 0} />;
    case "button": return <FrameButton look={request.look} button={request.button} />;
    default: return undefined; // answered as "failed: not painted by this painter"
  }
});
```

The Rust twin is `kit::render_picture(view, PictureSpec { width, height, scale, appearance }) ->
Result<Picture, PictureError>` and `kit::painter::serve(set, |request| -> Option<View>)`.

- **One at a time, in order.** Pictures render on one off-screen runtime, one after another; a
  picture asked while another renders waits in a queue (bounded at 64; past that the promise is
  rejected with `busy`). Two at once would mean two runtimes and twice the memory, for a caller
  (the painter) that is asked one piece at a time anyway. **Open:** whether a caller outside the
  painter needs more than one in flight; nobody does today.
- **Failures are kinds**, as for images: `tooLarge` (over 8192 px a side), `needsGpu` (the tree
  uses something only the GPU path draws, named in `detail`), `busy`, `failed`.
- The tree is a full React tree: state and effects run once, the first frame is painted after
  fonts and pictures it uses are loaded (the same rule as inspect `idle`), then it is unmounted.
  Animations are not run: the picture is the tree at rest.

## Where it sits

- **core** (`kit_core`): `PictureSpec`, `Picture`, `PictureError`, the protocol messages
  `renderPicture` / `pictureDone`, and the painter's `PaintRequest` / `PaintKind` in words of our
  own (kind, state, scale, appearance, size, text, a/b). Nothing here names the renderer or Wayland.
- **backend-rune**: the off-screen runtime and the CPU paint (below), and, on Linux only, the
  `rouge_painter_v1` client: it binds the global, says `hello`, turns each `paint` event into a
  `PaintRequest`, hands it to the app, renders the answer, copies the pixels into a `wl_shm`
  buffer and sends `piece` or `failed`. The app's code never sees the protocol; on macOS and in
  tests `painter.serve` gets requests from a test source instead (`KIT_PAINTER_SCRIPT`, a file of
  requests), so its behaviour is checked without a compositor.
- **React** (`@rouge/kit`): `renderPicture` and `painter.serve`, through node-host's napi, the
  same reconciler with a second root.
- **inspect** lists an off-screen picture while it renders, as a window of kind `picture`
  with its spec, and `inspect pictures` gives the last 16: spec, time to paint, bytes, and the
  failure if any. `inspect snapshot` of a picture writes its PNG.

The Wayland client crates (`wayland-client`, `wayland-scanner`, MIT) are already in the lock
through the renderer, so the painter adds no dependency. **Open:** whether backend-rune may name
them directly or must reach them through the renderer's re-export; this changes no licence.

## The renderer

Read in the fork (read only), at our pin:

- **CPU path, no surface:** `rune::render::cpu_boot` (feature `cpu-boot`, in our default set)
  paints a frame's draw data (instances, glyph atlas, image atlas) into a `Bgra8` buffer across
  threads, the bytes the GPU would write to a `Bgra8Unorm` swap chain. Headless runs already use it
  (`tooling/headless/frame/cpu.rs`, `CpuFirst::Only`: "must not initialize GPU"). It refuses what
  only the GPU draws (`Scene::needs_gpu`: a blurred or isolated layer, a backdrop blur, a layer
  mask, an element shader, a native surface, a glyph drawn from its outline) instead of guessing.
- **GPU path, no surface:** `Gpu::headless()` and `Renderer::render_runtime_to_offscreen` into a
  `rune_render::Offscreen`, then a read-back; this is what the control socket's `snap` uses.
- **Headless runtime:** `App::headless_runtime(size, env)` builds a `Runtime` without a window.

**The painter uses the CPU path.** No wgpu device, no driver, no GPU process: the 291 MB of the
shell surface's GPU process does not apply. Expected resident size of a painter that stays
running: Node and React (not yet measured apart from a surface) plus the renderer's runtime, fonts and one target (2048 x 128 x 4 = 1 MiB): **about
60 to 80 MB, an estimate to be measured at stage 1**. Over 100 MB, the next step is the one the
compositor's document names: a painter that exits after painting.

A fork change is likely and small: `cpu_boot::paint` and `Scene` are public, but the step from a
`Runtime` to a `Scene` (layout, instance list, atlas fills) is crate-private inside the headless
frame loop. **Open:** the exact patch. Stage 1 starts by writing it as
`kit/patches/rune/proposed/offscreen-cpu.patch` (one public function: a `Runtime` and a size in,
premultiplied pixels or `NeedsGpu` out), for the coordinator, before anything else is built.

**Open, and it decides what the painter may draw:** whether our window shadow (a blurred shape)
and a 13 pt title at scale 2 pass `needs_gpu`. If the shadow is a blurred layer, the shadow piece
is drawn as its own 9-slice from an analytic shape in the CPU path's box-shadow kind, or the
painter falls back to the GPU path for that piece alone and the cost is measured.

## Expected cost, and how it is measured

| Piece | Pixels | Expected, warm | Expected, first |
| --- | --- | --- | --- |
| Title, 1024 x 64 pt at scale 2 | 2048 x 128 | under 10 ms | under 150 ms (fonts, React mount) |
| Shadow 9-slice, corner 12, reach 40, scale 2 | 104 x 104 a corner, about 512 x 512 in all | under 15 ms | as above |

Estimates, not measurements. Measured by a bench in `tests/bench/pictures.py`: each piece 50
times after 3 warm-ups, median and worst of `renderPicture` from call to pixels, and the resident
size of the process before and after, on the remote machine (arm64) and in the VM (the image),
printed as REPORT lines.

## Stages, each landable alone

1. **Off-screen pictures, no painter.** The fork patch; core's types; backend's off-screen runtime
   on the CPU path; `renderPicture` in Rust and React; inspect's `picture` kind. Checked by a
   behaviour part (`pictures`): two trees (a solid block with a 1 pt border, and a line of text)
   each at scale 1 and 2, pixels read and compared at fixed points against known colors; a tree
   that needs the GPU fails with `needsGpu`; 65 asked at once gives one `busy`. Plus the bench.
2. **The painter's client in the Linux backend.** `painter.serve`, the protocol client, the test
   source for macOS and the suites; a behaviour check against the compositor's test client
   (the compositor's stage 2.1 painter replaced by ours for the duration of the check).
3. **The painter app** (`desktop/apps/shell-painter`): bars, buttons, titles, shadows, corner masks
   and cursors from our components, declared in `shell.d` like the background; the compositor's
   own test painter stays for its checks.
4. **Memory decision:** measured on the image; stays running if well under 100 MB, else exits
   after painting.
