---
id: T075
title: First visit to a heavy screen costs 3 to 5 frames
status: in-progress
owner: reliability agent
area: kit
created: 2026-12-17
updated: 2026-12-17T07:55Z
---

## Goal

Found in T073: the first visit to a screen with many elements takes 40 to 80 ms from the press to the frame on a quiet machine, against 10 to 20 ms for a light one, and the owner has remarked on slowness moving between pages. Medians over 12 runs on the build machine: the bounce lists entry 77 ms (React's render 52 ms, 469 operations), the 10,000-row list screen 59 ms (render 36 ms, 977 operations), the template big list 51 ms (11 operations and 428 KB of records; 12 ms committing, 8 ms applying), the scroll bar entries 41 to 47 ms (render 12 ms, about 1,200 operations, then 20 to 28 ms in the renderer laying out and painting the new tree). Find where the time goes in each of the three shapes (React render of many small components; a large record payload; the renderer's first layout and paint of about 600 elements) and bring a first visit to within two frames, or say what bounds it. D70 holds: one pass, no deferred content.

## Done when

- [ ] A profile of each of the three shapes, with the share of each stage.
- [ ] First visits within two frames on a quiet machine, or the bound explained, with a check that holds it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T07:37Z assigned: reliability agent
- 2026-12-17T07:37Z started
- 2026-12-17T07:55Z Profiling set up in the build machine (rouge-de-ts): the canvas in dev mode with a V8 CPU profile of the app's thread (scratch hook, not committed), 6 first visits each to the heavy entries; and the canvas as a production bundle for comparison. RUNE_FRAME_LOG writes nothing on the Linux session (the live frame log needs stamps the software path does not set), so the renderer's side is to be profiled with perf on a module built with symbols.
