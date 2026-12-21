---
id: T156
title: Renderer: the software painter does not draw rotation, perspective turns or one-axis scale
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T06:46Z
---

## Goal

Found in T146: on the software painter (Linux, headless, which is what every picture and behaviour check in the workflow uses) an element's rotation, a turn with perspective and a scale along one axis are not drawn: the element's reported box is transformed, the picture is not.

Uniform scale, offset and opacity are drawn. On the Mac's GPU painter rotation is drawn (rotate-12 and rotate-45, looked at by the coordinator on 2026-12-18).

So nothing that turns can be checked by a picture in the workflow, and a Linux machine without a GPU painter would not show it.

Find where the software painter drops the transform (the renderer has code for turned layers in both painters, by the T146 agent's reading), fix it on our fork, and hold it with a picture check.

## Done when

- [ ] The cause named, with the smallest picture that shows it: rotation, a perspective turn and a one-axis scale, on the software painter and on the GPU painter
- [ ] A patch on the fork makes the software painter draw them as the GPU painter does (within the tolerance of antialiasing); the cost per frame stated
- [ ] A conformance picture holds rotation, a perspective turn and a one-axis scale on both architectures; T146's tilt-drawn check passes without its exemption
- [ ] The workflow run read by the coordinator; landed on main
