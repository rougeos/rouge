---
id: T588
title: Compositor: one unreadable buffer loses a whole frame on the CPU painter
status: in-progress
owner: blur agent
area: kit
created: 2026-12-23
updated: 2026-12-23T00:22Z
---

## Goal

On the CPU painter, one client can make one whole frame fail for everyone. Found on 2026-12-22 by the blur's agent with a probe, on main and not caused by the blur.

The probe: a window's buffer is attached and drawn, then the file under its shared memory pool is cut to nothing. At the next frame that reads it, the whole output's frame is not drawn ('frames not drawn 1'). The client is then ended with a protocol error, and frames are drawn again.

On the GPU painter nothing is lost: the picture was copied at commit and the pool is not read again.

Not measured yet: a client that reconnects and repeats it, which would lose a frame each time. The laptop and the lab machine draw with the GPU; the CPU painter is what virtual machines and a machine with no working GPU use.

## Done when

- [ ] The probe as a check that fails on main: the frame in which a client's buffer cannot be read is still drawn for everyone else, on both painters
- [ ] What that client's surface shows in that frame, and that the client is ended as today, written in the README; no frame lost when it reconnects and repeats, measured over a hundred rounds
- [ ] The cost of the cure on a frame with nothing wrong: none measurable, with the figures

## Log

- 2026-12-23T00:22Z started
