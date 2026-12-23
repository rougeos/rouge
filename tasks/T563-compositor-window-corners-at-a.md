---
id: T563
title: Compositor: window corners at a fractional scale on the cpu painter
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-23T08:46Z
---

## Goal

On the cpu painter at a fractional scale (seen at 1.5), a window's rounded corners are drawn from corner pieces that are resampled, so they are soft, about 4 pixels wide, and no longer follow the exact curve. With the blur behind a window (T530) it shows as a small light square at each corner of a dark material, between the soft piece and the material's exact cut.

Scales 1 and 2 are clean on both painters, and the gpu painter is clean at 1.5. So this is the fallback painter at a fractional scale only.

It is not fixed inside the blur's work: the corner pieces are drawn for the output's real scale, or the corner is cut as the material's is.

## Done when

- [ ] The corner of a framed window on the cpu painter at 1.25, 1.5 and 1.75 follows the same curve as at 1 and 2, within one device pixel, with and without a material behind it; a picture check for each
- [ ] The frame's cost on the cpu painter is measured before and after

## Log

- 2026-12-23T08:46Z Seen on T530's pictures, 2026-12-23: on the software painter at scale 2, a real app window (Files) has square corners; the GPU painter rounds it. So scale 2 is not clean on both painters. Likely T377's known limit, a window whose buffer goes through a viewport; the compositor's own reason follows from T530's agent. A virtual machine without a GPU meets it.
