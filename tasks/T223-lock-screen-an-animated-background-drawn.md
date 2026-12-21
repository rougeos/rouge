---
id: T223
title: Lock screen: an animated background drawn by real GPU code, at the quality of a console's
status: done
owner: lock screen agent
area: kit
created: 2026-12-18
updated: 2026-12-19T01:34Z
parent: T205
---

## Goal

The owner, 2026-12-18, on the lock screen's animated backgrounds (T205): "the Light Bands animated wallpaper is a good first try, but it's nowhere near the quality that we need.

When I look at the PS5 background, it looks like a high quality video game.

It's like very smoothly animated with sub pixel positioning and depth of field effects, and it looks like actual dusts of sand just going around.

So, I think I don't think we're going to be able to get something this high quality with the current renderer.

So, we might need something where like we use an actual 3D engine, like 3GS or I don't know, some kind of actual GPU 3D engine to drive that texture in the background."

The coordinator's reading, to be confirmed or refuted by the work:
- the quality asked for comes from the technique (thousands of particles in three dimensions moved by a flow field, a camera with depth of field, light added in a wide-range buffer, dithering against banding), not from a particular engine;
- our renderer already draws through a GPU interface (wgpu) and already brings video frames into a scene as textures, so a scene drawn by our own pipelines on the same device is the shortest path, and an engine made for a browser would bring a second GPU stack with it.

## Choice

The dust is in your canvas (restarted a moment ago): Prototypes / Desktop, 'Lock screen (compare)', Background: Dust, now first in the switch; the knobs set depth of field, brightness, density, speed and color.
It is drawn by our own GPU code on the renderer's device, at the display's rate: thousands of grains placed between pixels by a function of time, a wind and a swirl, a drifting camera with depth of field, a shaft of light, tone-mapped and dithered against banding.
Two more entries show stills (four moments; depth of field and density).
No 3D engine was needed and none was added.
Is this the quality you meant?

1. Yes, this is the direction: keep tuning it (I will say what)
2. Closer, but not there: I will describe what is missing
3. No: try a real 3D engine after all

## Answer

- 2026-12-19T01:33Z option 1: Yes, this is the direction: keep tuning it (I will say what); Given in conversation with the coordinator, 2026-12-18: "Dust animation is MUCH better than first try. Let's keep this one around and let's try another" (the other is T-next: gold, the clock inside the scene, moving rays, a zoom through the grains at sign-in).

## Done when

- [ ] How a scene drawn by our own GPU code enters the interface:
  - read in the renderer at the pin (its GPU device, its external texture path, its effect crates), the options compared (our own pipelines on the renderer's GPU device; a Rust 3D engine; a JavaScript 3D engine with its own GPU stack), with what each costs in dependencies, memory, start-up and power;
  - a recommendation logged before the large part
- [ ] A first animated background at the quality asked for, in the canvas's lock screen entry as a new background beside the existing ones: particles in depth placed between pixels, depth of field, soft light, no banding in the dark gradients, smooth at the display's rate;
  - with a still picture where there is no GPU
- [ ] Its cost measured on a GPU (frame time, GPU and processor use, power where it can be read) and its rules for stopping (screen off, on battery, reduced motion)
- [ ] Run read by the coordinator, landed on main, the owner's canvas rebuilt; the owner judges the motion

## Log

- 2026-12-18T23:41Z started
- 2026-12-18T23:49Z Stage 1, read at the pin (752c5e70), nothing built.
  - (1) The renderer owns one wgpu 30 device and queue (rune::render::Gpu) and hands them, with the frame's command encoder, to an app's compositor every frame:
  - App::effect_compositor with an EffectRegistry of EffectPainter { prepare(PaintFrame), draw(RenderPass, EffectSite), animating(), release_gpu() }.
  - An element marked El::effect(mark) keeps its place in paint order (rect, clip, corners, opacity) and the painter draws there;
  - in prepare the same frame's slots and their pixel rects are readable (PaintFrame::effect_slots), so a scene can be rendered offscreen at exactly the slot's size, then composited in the slot. animating() true keeps frames at the display's rate with no view run;
  - the time is PaintFrame::t(). Our own Rgba16Float targets work; the window is 8-bit sRGB unless wide color is on, so the scene tone-maps and dithers itself when it composites.
  - WGSL is translated for Metal at run time (no Metal version to write). So no renderer patch is needed.
  - (2) The texture path for video (NativeSurface, our surface element) takes OS handles or bytes only, not a wgpu texture: wrong tool here. rune-fx (glow, aurora, fills) is a per-pixel pass with no state and not reachable from elements;
  - no particles, camera or depth of field exist anywhere.
  - (3) Without a GPU: the CPU painter draws an effect slot's fallback color; Cx::render_tier and rune_gpu's is_software_adapter tell a software GL (the build machine's llvmpipe) from a GPU.
  - Options: (a) our own WGSL on that device: no new dependency, no copy, one device;
  - (b) Rust engines: bevy_render 0.20 (MIT/Apache) can take our device but brings its app, ECS and render world and ties our wgpu major to its (30 now); kiss3d (BSD-3) owns its window;
  - three-d and fyrox are OpenGL, not wgpu;
  - rend3 is archived. (c) three.js (MIT, about 0.8 MB min) under Node needs Dawn for Node (webgpu npm, MIT/BSD-3, about 20 MB native per platform, cannot present) or headless-gl (BSD-2, WebGL1, needs X on Linux): a second GPU device and an 8 MB (1080p) GPU-to-CPU-to-GPU copy each frame.
  - No copyleft licence among any of them. Recommendation, confirming the coordinator's reading: (a).
  - Nothing to add to Cargo.
  - Plan: a kit element kind 'scene' (name plus numeric params) drawn by kit-backend-rune through an effect painter, the first scene 'dust':
  - 20k to 40k particles whose positions are a function of seed and time in the vertex shader (no state, any frame computable for stills and frozen entries), curl-noise displacement,
  - a perspective camera, a disc per particle sized by its circle of confusion with energy kept, additive into Rgba16Float, then a compose pass with a soft light volume, a tone curve and triangular dither.
  - Still picture on software adapters and with the frozen flag.
- 2026-12-19T00:05Z Built on kit/t223, no renderer patch: a 'scene' element kind in the core and the React renderer (SceneView in @rouge-kit/react: a scene by name with numbers by name), drawn in kit-backend-rune (scene.rs, scene/dust.wgsl) by an effect compositor on the renderer's device;
  - a frame without a scene is the renderer's own pass.
  - The dust: 4k to 36k grains whose places are a function of seed and time in the vertex shader (no state), a wind plus the curl of a three-octave wave potential (divergence-free swirl),
  - a perspective camera drifting, a thin-lens circle of confusion per grain with its light kept (capped at 18 pt), additive into Rgba16Float at the element's size, then a compose pass:
  - a deep gradient of the color, a soft shaft of light the grains are lit by, a vignette, a soft-shoulder tone curve, the target's encoding, a triangular dither of one step.
  - On a software adapter (the build machine's llvmpipe) one still picture and no more frames; the CPU painter fills the slot with a flat color near the scene's.
  - In the canvas: Dust first in the live entry's background switch (knobs: depth of field, brightness), a fifth column in the backgrounds grid (now at 24%), the Lab frame-cost entry, and two entries of stills (four moments; depth of field and density).
  - Remote checks: type check, structure, unit tests and picture checks pass; pictures read (drawn by llvmpipe). Building on the macOS VM to measure on its GPU.
- 2026-12-19T00:20Z A compositor attached costs frames without a scene: one container, light bands at 1920x1080 on llvmpipe, 3.4 ms to encode a frame on the branch against 1.4 to 1.7 ms on main (without glows; 5.4 against 3.7 to 4.9 with).
  - The renderer takes its compositor path whenever one is attached (and on macOS asks for a copyable drawable).
  - So the compositor is now attached only to a window that asks for scenes: launch({ scenes: true }) or KIT_SCENES=on; the canvas asks; elsewhere a scene is a flat color and the window says so once.
  - Re-measuring.
- 2026-12-19T00:24Z Measured again in one run, the same container (llvmpipe, 1920x1080, light bands): without glows 1.39 to 1.51 ms to encode a frame with the compositor attached against 1.29 to 1.38 ms without;
  - with glows 3.24 to 3.47 against 3.25 to 3.31; cores 0.15 to 0.17 against 0.14 to 0.15.
  - The earlier gap (3.4 against 1.4 ms) did not reproduce: the machine was busier then. So the opt-in is reverted: every window can draw scenes, nothing for a developer to turn on.
  - Same run: type check, structure test and the components' 30 unit tests pass; 8 lock screen entries snapshot;
  - picture checks pass; dust at 1920x1080 on llvmpipe draws one still frame (5.7 ms) and then nothing (0.01 to 0.11 cores).
- 2026-12-19T00:53Z macOS test VM (paravirtual Metal GPU): the dust draws and animates on the GPU.
  - 1920x1080, medium: 193 frames in 3.2 s, interval median 16.7 ms, p95 19.9, longest 20.7; processor part of a frame 0.26 ms to encode, 0.09 ms to update.
  - Two grains move 0.12 and 0.14 px a frame at a steady 7.2 and 8.3 px/s, sub-pixel and without snapping. GPU pictures at scale 2 taken there.
  - The VM reports no GPU use, so the GPU's own time is not measured. Tuned after its pictures: the middle held back behind the text, dimmer outside the shaft, 3,000 to 26,000 grains.
  - Merged origin/main (clean) and pushed 4922a38b: workflow run 50421000386.
- 2026-12-19T01:15Z Run 50421000386 on 4922a38b (origin/main merged) passed: build, macOS compile, conformance, unit and pictures, both behaviour shards (arm64). Ready for the coordinator to read and land.
  - On the VM, the live-window path (shots and processor time) hangs, probably behind its locked screen, so processor time on a GPU is not measured;
  - frame times and GPU pictures were taken through the recording and the offscreen snapshot host.
  - Not done: the lock screen's own rules for battery and reduced motion still need the OS (the scene takes them as 'time').
- 2026-12-19T01:20Z Landed on main as e7b0d3e8 (branch run 50421000386 read by the agent: arm64 jobs and the macOS compile green; clean merge onto main with the new renderer pin; merged tree type-checked, structure and style tests 10/10; the core and the packages name nothing of the renderer).
  - Mac module rebuilt (133 s), the owner's canvas and Tasks app reopened (healthy, 225 entries; recording rec-60). Every entry rendered on the Mac before and after: 439 of 446 pictures identical;
  - what differs is the lock screen's live entry and its backgrounds grid (the dust added, first in the switch), the motion loops, and the overlay entry 'every change in C' whose picture is unsteady on its own.
  - The coordinator looked at the dust on the Mac's GPU, off screen: the four moments (a shaft of light at the top left, grains of several sizes with out-of-focus discs) and the live entry in layout A (clock, three people and the field legible over it).
  - The motion is the owner's to judge. Question in the inbox.
- 2026-12-19T01:20Z asked: The dust is in your canvas (restarted a moment ago): Prototypes / Desktop, 'Lock screen (compare)', Background: Dust, now first in the switch;
  - the knobs set depth of field, brightness, density, speed and color.
  - It is drawn by our own GPU code on the renderer's device, at the display's rate: thousands of grains placed between pixels by a function of time, a wind and a swirl, a drifting camera with depth of field, a shaft of light, tone-mapped and dithered against banding.
  - Two more entries show stills (four moments; depth of field and density). No 3D engine was needed and none was added.
  - Is this the quality you meant? (1: Yes, this is the direction: keep tuning it (I will say what); 2: Closer, but not there: I will describe what is missing; 3: No: try a real 3D engine after all)
- 2026-12-19T01:33Z answered: option 1 (Yes, this is the direction: keep tuning it (I will say what)); Given in conversation with the coordinator, 2026-12-18: "Dust animation is MUCH better than first try.
  - Let's keep this one around and let's try another" (the other is T-next: gold, the clock inside the scene, moving rays, a zoom through the grains at sign-in).
- 2026-12-19T01:34Z done

## Result

The scene element kind and the dust are on main (e7b0d3e8) and in the owner's canvas; the owner keeps the dust ("MUCH better than first try") and asked for a second scene, which is T232.
