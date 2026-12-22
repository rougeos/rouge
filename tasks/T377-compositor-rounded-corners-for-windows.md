---
id: T377
title: Compositor: rounded corners for windows drawn by the GPU and at fractional scales
status: in-progress
owner: display scale agent
area: kit
created: 2026-12-22
updated: 2026-12-22T00:54Z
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
