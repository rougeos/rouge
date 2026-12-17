---
id: T075
title: First visit to a heavy screen costs 3 to 5 frames
status: in-progress
owner: reliability agent
area: kit
created: 2026-12-17
updated: 2026-12-17T08:10Z
---

## Goal

Found in T073: the first visit to a screen with many elements takes 40 to 80 ms from the press to the frame on a quiet machine, against 10 to 20 ms for a light one, and the owner has remarked on slowness moving between pages. Medians over 12 runs on the build machine: the bounce lists entry 77 ms (React's render 52 ms, 469 operations), the 10,000-row list screen 59 ms (render 36 ms, 977 operations), the template big list 51 ms (11 operations and 428 KB of records; 12 ms committing, 8 ms applying), the scroll bar entries 41 to 47 ms (render 12 ms, about 1,200 operations, then 20 to 28 ms in the renderer laying out and painting the new tree). Find where the time goes in each of the three shapes (React render of many small components; a large record payload; the renderer's first layout and paint of about 600 elements) and bring a first visit to within two frames, or say what bounds it. D70 holds: one pass, no deferred content.

## Done when

- [x] A profile of each of the three shapes, with the share of each stage.
- [ ] First visits within two frames on a quiet machine, or the bound explained, with a check that holds it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T07:37Z assigned: reliability agent
- 2026-12-17T07:37Z started
- 2026-12-17T07:55Z Profiling set up in the build machine (rouge-de-ts): the canvas in dev mode with a V8 CPU profile of the app's thread (scratch hook, not committed), 6 first visits each to the heavy entries; and the canvas as a production bundle for comparison. RUNE_FRAME_LOG writes nothing on the Linux session (the live frame log needs stamps the software path does not set), so the renderer's side is to be profiled with perf on a module built with symbols.
- 2026-12-17T08:09Z Profile done (rouge-de-ts, arm64, Linux software painter, load under 1.5, 5-6 first visits per entry; dev canvas with a V8 profile of the app's thread, production bundle with a V8 profile and with perf on a module built with symbols). Dev vs production press-to-frame medians: bounce lists 41.5/40.0 ms, 10,000 rows 45.8/33.5, template 34.8/40.9, scroll bar insets 41.9/20.8, scroll bar 34.2/21.3, compare 28.4/21.1. Shares: many small components = React's development build and our dev JSX runtime (most of the render in dev, gone in production), compiling the row templates in template.ts (about 30% of the bounce lists' render in both builds), and in the 10,000-row screens the fixture query of all 10,000 rows from SQLite (about half the app thread's time, 11-12 ms). Large payload = decoding 438 KB of JSON into generic values on the app thread (apply 5-6 ms) plus the same SQLite query. About 600 elements = 17-21 ms on the drawing thread, of which layout 0.1-0.4 ms, text 0.6-1.8, paint under 1; the rest is the allocator (about a third), reading and freeing the generic JSON property maps (about a fifth) and building the renderer's elements (about a fifth). Shares sent to the coordinator; no change made yet.
- 2026-12-17T08:09Z checked: A profile of each of the three shapes, with the share of each stage.
- 2026-12-17T08:10Z Coordinator's decisions: first the call stacks of the drawing thread's allocator share (ours against the renderer's), then (a) in two measured steps, then (b), then numbers and a proposal for dev mode (c); the 10,000-row screens are left out of the two-frame target (their bound is the screen reading all 10,000 rows from SQLite, 11-12 ms).
