---
id: T465
title: macOS: the first start compiles the shaders at run time (5 to 7 s), the precompiled libraries being stale
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T09:43Z
---

## Goal

On macOS a first start with no pipeline cache takes 5 to 7 seconds on main, measured by the pill-ends agent on 2026-12-22 (a one-entry canvas, six starts): the shaders are compiled at run time, because the precompiled Metal libraries and their sentinels in the renderer have been stale since our corner patch changed the shader sources. A warm start is about 0.85 s.

Find what regenerating them takes without running the renderer's own tests (which we never do), whether it can be a step of the fork's move, and what a cold start is with them fresh.

## Done when

- [ ] Measured: a cold and a warm start on macOS with stale and with fresh libraries, same machine, alternated.
- [ ] A way to regenerate them that does not compile or run the renderer's test suite, written into the fork's steps; or the reason there is none, and what the cold start costs a person (once per update, or more often).
- [ ] Checked by the coordinator and on main.
