# Patches we carry on Rune

Rune is the renderer behind `crates/backend-rune` (specs/13-app-framework.md, section 10). Its
source is never committed here. `kit/Cargo.toml` pins it by commit from our own fork,
`rougeos/rune`, branch `patched`: upstream at a chosen commit, plus one commit per patch below.
We make no requests to Rune's maintainers for now (D67).

This folder is the record of what each patch is for: one note per patch.

## Moving to a newer upstream

1. In a clone of the fork: fetch upstream, rebase `patched` onto the chosen upstream commit,
   fix any patch that no longer applies, and push the branch (a rebase needs a forced push of
   that branch; keep the old tip under a dated tag first, so older pins of ours still resolve).
2. In `kit/Cargo.toml`: put the new tip's revision on the seven lines that name the renderer,
   and run `cargo update -p rune`.
3. Build, and run the unit tests and the conformance suite.

Upstream base today: `2276b3dec29c5a7b4e03c38ee813e25e446d3348`.

## The patches

### Linux: the event loop off the main thread

- **What**: on Linux, when `RUNE_ANY_THREAD` is set, Rune builds its event loop with winit's
  `with_any_thread(true)`, so the loop may run on a thread other than the process's main
  thread. Seven lines in `crates/rune/src/window/event_loop.rs`, behind
  `#[cfg(target_os = "linux")]`.
- **Why**: the single-context variant (specs/13-app-framework.md, section 4): the app's
  JavaScript runs on Node's main thread and the drawing loop on a thread of the native
  module's own, so a process has one JavaScript context instead of two. The proof measured it
  at about 10 MB less memory per app and a faster start (its `opt/README.md`). Wayland and X11
  allow an event loop off the main thread; macOS does not, so there the two-context model is the
  only one.
- **Who uses it**: `kit-backend-rune`'s `run_detached` sets the variable; `kit-react start
  --single` asks for it. Against an unpatched Rune, the renderer refuses to start and the launcher
  reports that the native module needs the patched renderer.
- **Upstream**: a small, opt-in change; a candidate to offer upstream when we contribute.

### Tunable scrolling physics

- **What**: a process-wide `ScrollPhysics` (`rune::set_scroll_physics`) in place of the
  constants behind touch and trackpad scrolling: the stretch past an end (coefficient and
  asymptote of the rubber band), the return to the edge (rate, the fraction of the speed carried
  into the stretch, and whether the return starts moving at once), and the momentum
  deceleration. `ScrollPhysics::RUNE`, the default, is Rune's behaviour unchanged;
  `ScrollPhysics::APPKIT` is the classic macOS model WebKit published in
  `Source/WebCore/platform/mac/ScrollAnimatorMac.mm` (revision `48bb35e344edb88bdd16767cf1e5db205e9fd3e4`,
  2011: `rubberbandStiffness` 20, `rubberbandAmplitude` 0.31, `rubberbandPeriod` 1.6, a stretch of
  the overscroll divided by the stiffness, and a return `(x0 + amplitude * v0 * t) * exp(-t *
  stiffness / period)`). When momentum crosses an edge the frame is split there, so the return
  starts from the speed at the edge. New file `crates/rune/src/scroll_physics.rs`; the rest is
  the constants read through it in `runtime/scroll/` and the momentum steps that used
  `SCROLL_DECAY`.
- **Why**: the framework's own scrolling follows classic macOS (D63) on every platform; Rune's
  defaults are iOS-like (a loose stretch and a long glide). The values we use and how they were
  fitted are in `kit/docs/backend.md`, "Scrolling physics".
- **Who uses it**: `kit-backend-rune` (`src/platform.rs`), from the core's
  `ScrollPhysics::Classic` (the default; `KIT_SCROLL_PHYSICS=renderer` restores Rune's).
- **Upstream**: opt-in, defaults unchanged; a candidate to offer upstream.

### Surfaces: premultiplied BGRA frames

- **What**: `NativeSurface::set_premultiplied(true)` declares that the surface's BGRA frames
  carry premultiplied alpha. The frame shader then divides the colour by alpha before
  converting it to linear light, and premultiplies again; other formats and the default
  (straight alpha) are unchanged. About 80 lines in `crates/rune-media/src/native_surface/`,
  with a unit test of the uniform and a changelog entry.
- **Why**: the web view (docs/web-view.md). Chromium hands its frames over as premultiplied
  BGRA, as compositors do; read as straight alpha, every translucent pixel is darkened twice.
  With the patch, a colour chart page matches the browser's own compositing to within one level
  in 255.
- **Who uses it**: `crates/backend-rune/src/surface.rs`, for every surface a producer presents
  premultiplied frames to.
- **Upstream**: small and opt-in; a candidate to offer upstream.
