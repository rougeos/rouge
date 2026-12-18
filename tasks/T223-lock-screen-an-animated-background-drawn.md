---
id: T223
title: Lock screen: an animated background drawn by real GPU code, at the quality of a console's
status: in-progress
owner: lock screen agent
area: kit
created: 2026-12-18
updated: 2026-12-18T23:41Z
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
