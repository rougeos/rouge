---
id: T465
title: macOS: the first start compiles the shaders at run time (5 to 7 s), the precompiled libraries being stale
status: in-progress
owner: t389-perf
area: kit
created: 2026-12-22
updated: 2026-12-23T22:55Z
---

## Goal

On macOS a first start with no pipeline cache takes 5 to 7 seconds on main, measured by the pill-ends agent on 2026-12-22 (a one-entry canvas, six starts): the shaders are compiled at run time, because the precompiled Metal libraries and their sentinels in the renderer have been stale since our corner patch changed the shader sources. A warm start is about 0.85 s.

Find what regenerating them takes without running the renderer's own tests (which we never do), whether it can be a step of the fork's move, and what a cold start is with them fresh.

## Done when

- [ ] Measured: a cold and a warm start on macOS with stale and with fresh libraries, same machine, alternated.
- [ ] A way to regenerate them that does not compile or run the renderer's test suite, written into the fork's steps; or the reason there is none, and what the cold start costs a person (once per update, or more often).
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-23T22:47Z assigned: t389-perf
- 2026-12-23T22:47Z started: Started: first how long a first start takes on a hosted macOS runner, with and without kept shaders, with stale and fresh libraries. Nothing runs on the owner's Mac.
- 2026-12-23T22:55Z A macOS trial is started (branch kit/t465-mac-trial, never to land).
  - It measures starts of two apps with the libraries as they are, makes the libraries again, builds the module with them, and measures both by turns, each start cold and then with what it kept.
  - The maker: the renderer's own script, with its two test runs replaced by one small program of ours. Nothing of the renderer's tests is compiled or run.
  - A check that needs no build tells when the shaders have changed since the libraries were made. On today's pin it says they are not known to match.
