---
id: T2474
title: Compositor: what keeps room at one edge has its place whoever starts first
status: in-progress
owner: t2411-drag-stop
area: kit
created: 2026-12-28
updated: 2026-12-28T21:01Z
parent: T780
---

## Goal

Seen on the test PC on 2026-12-28 with image 1.20261228.8253.

In one session the dock lay below the development strip, in the next one above it. Where it lies below, the strip covers the label over a dock icon but for its last rows of pixels.

The compositor stacks what keeps room at an edge in the order in which the surfaces came. Only our own images have the strip, but any second piece at that edge would do the same.

The place comes from the order in the piece files instead: the desktop's own program (20) lies nearest to the windows, and what has a higher order lies nearer to the screen's edge.

## Done when

- [ ] Two pieces of the shell that keep room at one edge lie in the order of their piece files, whichever starts first and also after one of them has ended and started again; seen red without the repair
- [ ] The dock's label over an icon is seen whole with the development strip there
- [ ] Windows that are already open keep their place while the order settles at the start

## Log

- 2026-12-28T21:01Z started
