---
id: T530
title: Blur behind a window: the compositor's part of the material
status: in-progress
owner: t530-blur
area: kit
created: 2026-12-22
updated: 2026-12-22T17:43Z
---

## Goal

The owner settled one material for menus, bars, sidebars, window chrome, the menu bar and the dock (D226, task T061).

Inside a window, the material blurs what the window itself draws behind it. A real window's frame cannot show the wallpaper or the windows behind it: that picture belongs to the compositor, and nothing in ours blurs behind a window yet. Until it does, a window's own chrome draws the material's opaque form.

This task is the compositor's part and the framework's request for it (Q96): how a window marks the region that wants blur, what the compositor draws there on the gpu and on the cpu renderer, and what it costs per frame while a window moves.

## Done when

- [ ] A written design: the request a window makes, existing Wayland protocols considered, the cost measured on both renderers, what a machine without a gpu shows
- [ ] The owner has seen a real window whose chrome shows the wallpaper through, and said whether it is right
- [ ] Built and checked in the compositor's workflow, with both outside readers on anything a client can newly ask

## Log

- 2026-12-22T15:44Z The owner, 2026-12-22T15:41Z, in T061's thread: "The material, opaque. But we need the blur asap, so let's prioritize that." Moved to the front of the plan; an agent starts on it now: a short design, a first build the owner can see, then the checks.
- 2026-12-22T15:46Z assigned: t530-blur
- 2026-12-22T15:46Z started
- 2026-12-22T15:56Z Design written: desktop/compositor/docs/proposals/blur-behind.md, with the draft protocol protocols/rouge-material-v1.xml (commit 9a7bb645 on kit/t530-blur-behind).
  - Proposal: our own rouge_material_v1 (per wl_surface, up to 16 rounded rectangles, a state event saying whether the blur is drawn) for our apps; ext-background-effect-v1 offered too, from Smithay's code at our pin, for other toolkits.
  - The look stays the compositor's constants (30 pt as a standard deviation, saturation 2.4); the tint is the client's pixels.
  - GLES: dual filter (five halvings give a standard deviation of about 31 px, six about 62, fitted on the impulse response). Pixman: a real blur on shrunk pictures, to be measured before it is settled.
  - Sent to the coordinator for a ruling; work goes on with the blur in the compositor.
- 2026-12-22T15:57Z The design's summary read and ruled on by the coordinator (commit 9a7bb645 on the work branch): a request of our own first, per surface, up to 16 rounded rectangles, look constants the compositor's; the public background-effect protocol for other toolkits as a second stage; the result must match the in-window material as pictures; the CPU renderer's answer after its numbers; the framework's half needs a small renderer accessor and one internal prop of the core, nothing new for a developer, built after the material (T061) is on main.
- 2026-12-22T15:58Z The coordinator's rulings on the design (agentcom, 15:57Z):
  - Ours first: rouge_material_v1 is stage 1, what the owner's first look needs. ext-background-effect-v1 is stage 2, a separate commit after stage 1 is seen, behind the same internals and caps. The old blur protocol is not offered. Claims about other desktops stay only with a public source, else no versions.
  - The look as proposed, with a requirement: the compositor's blur must match the in-window material (the renderer's bg-material + backdrop-material) as pictures within a stated tolerance, at scale 1 and 2; a picture now, a check later.
  - The doc adds: a surface fully transparent over its material (drawn, the bounded cost), and how 'seen' is computed (the compositor's own stacking).
  - Pixman: numbers first; --material off is fine. If the real blur cannot hold a frame while a window moves, prefer a blur frozen during the move over a wallpaper-only blur, each shown in a picture first.
  - Framework: a renderer patch proposed (an accessor only); one internal core prop and one platform state, names proposed in the doc for a ruling, built only after T061 is on main.
  - Order: the GLES blur and its pictures, the pixman numbers, then the framework half.
- 2026-12-22T16:17Z First draft of the blur committed (7b02dd44, [skip ci]): material.rs (the protocol), blur.rs (dual filter + saturation on OpenGL ES, a CPU blur for pixman), materials placed behind their surfaces in the scene, a control request, the probe client's commands. Building on the remote machine.
- 2026-12-22T16:22Z Ruling 8a answered and confirmed: the material stays per wl_surface; the renderer accessor is written as kit/patches/rune/proposed/wayland-surface.patch (rune::wayland_surface(), beside wayland_toplevel, against the pin cb0f6aa1).
  - Design doc updated with the rulings: stage 1 ours, stage 2 ext-background-effect; no version claims about other desktops; how 'seen' is computed; a transparent surface; pixman numbers first with the frozen-during-move alternative; the matching tolerance proposed; names proposed for the framework's half (isWindowMaterial, material:).
- 2026-12-22T16:34Z First remote build (20261222-161659-0f56, after the machine's outage): one error, the scene's element macro takes no path in its bound; fixed. One batched job started (20261222-163351-d924): build, unit tests, then test/material-look.py for pictures and timings on both renderers at scale 1 and 2.
- 2026-12-22T16:42Z Waiting on the remote machine's queue since 16:34Z for one batched job (20261222-163351-d924: build, unit tests, pictures and timings); the queue holds about ten jobs. Nothing else of B to do without its result.
- 2026-12-22T16:54Z Batched job 20261222-163351-d924 failed to compile: five errors (Smithay's GLES frame takes its program as an argument at our pin; an empty Weak has no default). Fixed; next job 20261222-165423-a3fe. Added a mode where a material is kept frozen while it moves and made again 150 ms after (set_material freeze), for the pixman pictures the coordinator asked to compare.
- 2026-12-22T17:08Z The blur works on both renderers (job 20261222-165423-a3fe: build clean, 4 unit tests pass, pictures drawn).
  - Measured on the remote build machine (software renderers; one 560x380 pt window of material over a busy window; 1280x800 pt):
  - OpenGL ES on llvmpipe, scale 1: full frame 2.6 ms without the material, 3.0 with it kept, 7.4 when blurred again; frames while dragging 8.4 median, 11.7 p95; one blur 3.0 to 3.5 ms; 3.0 MB held.
  - llvmpipe, scale 2: 5.5 / 6.0 / 17.2 ms; drag 15.0 median, 18.9 p95; one blur 8.6 to 8.9 ms; 12.2 MB.
  - pixman, scale 1: 0.5 / 0.5 / 3.8 ms; drag 3.7 median; one blur 3.2 ms; 2.5 MB.
  - pixman, scale 2: 2.8 / 2.7 / 15.2 ms; drag 14.7 median, 14.8 p95; one blur 12.1 ms; 10.0 MB.
  - Idle 1 s: no frame, no blur, on all four.
  - The background layer failed in that run (layer-shell is for shell processes only) and the test painter's shadows are flat black; fixed in the script, pictures again in 20261222-170820-e6cd.
- 2026-12-22T17:33Z Pictures of job 20261222-170820-e6cd showed a band inside the material window's edge: the window's shadow slices reach under its edge by its radius and were drawn over the material. Fixed: the material is drawn in front of its own shadow, and the shadow is left out of what it blurs. Measured again in that job (frozen mode too): pixman scale 2 drag 18.0 ms median while blurring, 3.4 ms frozen; llvmpipe scale 2 drag 15.4, frozen 10.5. Pictures again in 20261222-173344-32ba.
- 2026-12-22T17:43Z Job 20261222-173344-32ba: the band at the window's edge is gone (OpenGL ES, scale 1 and 2, light and dark, a drag, the frozen drag). The pixman scenes there had square corners: that job ran before the commit that gives them the painter's corner masks. Pictures again on the merge with main: 20261222-174257-449c.
