---
id: T377
title: Compositor: rounded corners for windows drawn by the GPU and at fractional scales
status: in-progress
owner: display scale agent
area: kit
created: 2026-12-22
updated: 2026-12-22T01:45Z
---

## Goal

On the laptop, windows have square corners. The owner, 2026-12-22, relayed by the Mac hardware coordinator from the visual test on the hardware:

"the windows don't have rounded corners. But I'm sure the kit coordinator is aware."

The coordinator looked at the hardware pictures (scale 1.75, 1.5 and 2): the Tasks window and the Demo window both end in square corners, while the control socket reports `radius: 18, radius_drawn: 18` for them.

The cause is a limit the compositor's README states: corners are cut by multiplying a copy of the client's pixels by the painter's mask, which works only for a shared-memory buffer shown whole. A window drawn by the GPU (a dmabuf, which is every app of ours on real hardware) or shown through a viewport (every fractional scale) keeps square corners "until the GLES path that clips in a shader". That path was never made a task. The checks run on software rendering with shared-memory buffers, so they pass.

It is the look of every window on the first machine the owner tries.

## Done when

- [ ] On the GLES renderer a window with a declared radius has rounded corners whatever its buffer (shared memory, dmabuf) and whatever the scale (1, 1.25, 1.5, 1.75, 2), clipped in a shader; its shadow follows the same shape
- [ ] The pixman renderer keeps today's mask path, and says so where it cannot round (a dmabuf never reaches it)
- [ ] The control socket's radius_drawn says what is really drawn: 0 where the corners are square
- [ ] A check on the GLES job reads the corner pixels of a window whose buffer is a dmabuf or goes through a viewport, at 1 and 1.5, first seen failing on main
- [ ] The coordinator has seen it on the image in the GPU virtual machine, and the Mac hardware coordinator has confirmed it on the laptop

## Log

- 2026-12-22T00:53Z Started on kit/t377-gles-corners from main at 95f1de51.
- 2026-12-22T00:54Z Consistent with the cause: the Mac hardware coordinator reports that our apps hand the compositor dmabuf buffers on the laptop, which is the case the mask path cannot round.
- 2026-12-22T01:05Z The check is written (step corners_any of the headless check), and is running on the remote machine against main's compositor.
  - A window drawn through a viewport (a buffer of twice its size at 1; of the scale's size at 1.5, 1.75 and 2), its radius declared through the shape protocol.
  - On GLES: outside each corner's curve, the background; inside, the window; the shadow drawn; radius_drawn the radius.
  - On pixman: square, radius_drawn 0, and one line in its log saying so.
  - On GLES: a shared-memory window's corners by the shader against pixman's mask path, at 1 and 2, the largest difference printed.
  - No dmabuf: the headless backend offers linux-dmabuf only with a hardware render node, so a viewport stands in. The mask path refuses both for the same reason, and the shader does not look at the buffer.
  - The test painter's corner mask is now the design's continuous corner, anti-aliased (it was a hard quarter disc), so the comparison is with the curve kit's painter draws.
- 2026-12-22T01:05Z The check fails on main (95f1de51 with only the check applied, the remote machine, GLES on llvmpipe and pixman). The failing lines:
  - FAIL gles at 1: a window drawn through a viewport (600x400 shown at 300x200 points): outside each corner's curve, what is behind it: [(51, 85, 170) x4]; inside, the window: [(51, 85, 170) x4]
  - FAIL gles at 1.5 (450x300), at 1.75 (525x350) and at 2 (600x400): the same, the window's color outside every curve.
  - FAIL pixman at 1, 1.5, 1.75 and 2: square corners as expected, but radius_drawn 16 (it is 0 in what is drawn), and nothing in its log (0 lines).
  - Passing on main already: the shadow is drawn 3 points out of the left edge at every scale on GLES (item 5: the painter's shadow is there; on the laptop it was hidden by the square corners over it).
  - Main's corners on GLES and pixman are both the mask path today: the largest difference between them at 1 and 2 is 1 of 255 (the background's rounding).
- 2026-12-22T01:20Z The shader path is built (on the branch, not pushed yet), and the check passes on the remote machine (GLES on llvmpipe):
  - How: Smithay's custom texture shader at our pin (compile_custom_texture_shader), set as the frame's texture program (override_default_tex_program) only while the damage inside the round corners' squares is drawn; the rest of each surface is drawn by the default program, blending and opaque fast path as before. Same pass, same target: no pass of its own, no copy.
  - Why this and not a pixel shader element: a pixel shader draws its own colour, it cannot sample the client's texture; the texture shader receives the client's texture whatever it is (shared memory, dmabuf, external), with Smithay's own variants (EXTERNAL, NO_ALPHA).
  - The curve: the design's continuous corner (the renderer fork's sd_continuous, the same formula), at the radius times the scale in device pixels, coverage = signed distance + half a pixel, clamped. Subsurfaces are cut the same; popups are not. A stuck window's dark layer is cut the same (one black pixel stretched, through the same program).
  - The fragment's position comes from the inverse of the frame's projection and viewport, so an output transform or the shrink way's inner pass are cut right.
  - PASS gles at 1, 1.5, 1.75 and 2 (a buffer through a viewport): outside each corner's curve the background (41, 46, 59); inside, the window (51, 85, 170); the shadow drawn (0, 0, 0) 3 points out; radius_drawn 16.
  - Shader against pixman's mask path, the same shared-memory window drawn at its scale: largest difference 8 of 255 at 1, 12 of 255 at 2 (where the mask's piece stops at the radius and the curve goes on to 1.25 times it, and 8-bit rounding).
  - A first run found a panic of mine on pixman (the new log line read the window's id while its data was borrowed): fixed before anything was pushed.
  - Now running: clippy and the whole check on both renderers.
- 2026-12-22T01:45Z Cost, six framed windows at 800x600 drawn in full, 100 frames, GLES on llvmpipe on the remote machine (the check's window_frames timing), five runs each:
  - Before (main's mask path, corners copied from shared memory): mean 4.93, 5.97, 5.41, 5.35, 5.02 ms; p95 6.73, 6.98, 6.96, 6.89, 6.69 ms.
  - After (the shader path): mean 5.04, 5.18, 5.23, 4.57, 4.34 ms; p95 5.45, 5.77, 6.83, 4.97, 5.05 ms.
  - So no cost seen on llvmpipe, rather a little less (no corner copies, no three-rectangle cut). No render pass is added: the corners' squares are drawn in the frame's own pass with another program.
  - A real GPU's time is still to be seen on the laptop.
  - Main merged in (the check in four parts, T365); the new step has its time in the check's table.
