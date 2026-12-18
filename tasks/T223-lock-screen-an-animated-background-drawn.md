---
id: T223
title: Lock screen: an animated background drawn by real GPU code, at the quality of a console's
status: in-progress
owner: lock screen agent
area: kit
created: 2026-12-18
updated: 2026-12-18T23:49Z
parent: T205
---

## Goal

The owner, 2026-12-18, on the lock screen's animated backgrounds (T205): "the Light Bands animated wallpaper is a good first try, but it's nowhere near the quality that we need. When I look at the PS5 background, it looks like a high quality video game. It's like very smoothly animated with sub pixel positioning and depth of field effects, and it looks like actual dusts of sand just going around. So, I think I don't think we're going to be able to get something this high quality with the current renderer. So, we might need something where like we use an actual 3D engine, like 3GS or I don't know, some kind of actual GPU 3D engine to drive that texture in the background."

The coordinator's reading, to be confirmed or refuted by the work: the quality asked for comes from the technique (thousands of particles in three dimensions moved by a flow field, a camera with depth of field, light added in a wide-range buffer, dithering against banding), not from a particular engine; our renderer already draws through a GPU interface (wgpu) and already brings video frames into a scene as textures, so a scene drawn by our own pipelines on the same device is the shortest path, and an engine made for a browser would bring a second GPU stack with it.

## Done when

- [ ] How a scene drawn by our own GPU code enters the interface: read in the renderer at the pin (its GPU device, its external texture path, its effect crates), the options compared (our own pipelines on the renderer's GPU device; a Rust 3D engine; a JavaScript 3D engine with its own GPU stack), with what each costs in dependencies, memory, start-up and power; a recommendation logged before the large part
- [ ] A first animated background at the quality asked for, in the canvas's lock screen entry as a new background beside the existing ones: particles in depth placed between pixels, depth of field, soft light, no banding in the dark gradients, smooth at the display's rate; with a still picture where there is no GPU
- [ ] Its cost measured on a GPU (frame time, GPU and processor use, power where it can be read) and its rules for stopping (screen off, on battery, reduced motion)
- [ ] Run read by the coordinator, landed on main, the owner's canvas rebuilt; the owner judges the motion

## Log

- 2026-12-18T23:41Z started
- 2026-12-18T23:49Z Stage 1, read at the pin (752c5e70), nothing built. (1) The renderer owns one wgpu 30 device and queue (rune::render::Gpu) and hands them, with the frame's command encoder, to an app's compositor every frame: App::effect_compositor with an EffectRegistry of EffectPainter { prepare(PaintFrame), draw(RenderPass, EffectSite), animating(), release_gpu() }. An element marked El::effect(mark) keeps its place in paint order (rect, clip, corners, opacity) and the painter draws there; in prepare the same frame's slots and their pixel rects are readable (PaintFrame::effect_slots), so a scene can be rendered offscreen at exactly the slot's size, then composited in the slot. animating() true keeps frames at the display's rate with no view run; the time is PaintFrame::t(). Our own Rgba16Float targets work; the window is 8-bit sRGB unless wide color is on, so the scene tone-maps and dithers itself when it composites. WGSL is translated for Metal at run time (no Metal version to write). So no renderer patch is needed. (2) The texture path for video (NativeSurface, our surface element) takes OS handles or bytes only, not a wgpu texture: wrong tool here. rune-fx (glow, aurora, fills) is a per-pixel pass with no state and not reachable from elements; no particles, camera or depth of field exist anywhere. (3) Without a GPU: the CPU painter draws an effect slot's fallback color; Cx::render_tier and rune_gpu's is_software_adapter tell a software GL (the build machine's llvmpipe) from a GPU. Options: (a) our own WGSL on that device: no new dependency, no copy, one device; (b) Rust engines: bevy_render 0.20 (MIT/Apache) can take our device but brings its app, ECS and render world and ties our wgpu major to its (30 now); kiss3d (BSD-3) owns its window; three-d and fyrox are OpenGL, not wgpu; rend3 is archived. (c) three.js (MIT, about 0.8 MB min) under Node needs Dawn for Node (webgpu npm, MIT/BSD-3, about 20 MB native per platform, cannot present) or headless-gl (BSD-2, WebGL1, needs X on Linux): a second GPU device and an 8 MB (1080p) GPU-to-CPU-to-GPU copy each frame. No copyleft licence among any of them. Recommendation, confirming the coordinator's reading: (a). Nothing to add to Cargo. Plan: a kit element kind 'scene' (name plus numeric params) drawn by kit-backend-rune through an effect painter, the first scene 'dust': 20k to 40k particles whose positions are a function of seed and time in the vertex shader (no state, any frame computable for stills and frozen entries), curl-noise displacement, a perspective camera, a disc per particle sized by its circle of confusion with energy kept, additive into Rgba16Float, then a compose pass with a soft light volume, a tone curve and triangular dither. Still picture on software adapters and with the frozen flag.
