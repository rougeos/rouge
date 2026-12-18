---
id: T135
title: Drags follow the pointer without the trip through the app: measured on the Mac, then moved to the interface thread
status: in-progress
owner: drag agent
area: kit
created: 2026-12-18
updated: 2026-12-18T03:32Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T115
---

## Goal

The owner, 2026-12-18, on the desktop example in the canvas: "There's a fairly big delay when dragging a window (inside the fake desktop) on mac. Any way we can improve that?" What is known: a drag's position goes pointer event, worker thread, the app's handler, a React commit, back to the interface thread, the next frame; on Linux with the CPU painter that is 2.3 frames behind the pointer with plain chrome and far more with the translucent material (T115). The app's own part is small on the owner's Mac (read from the live canvas: 0.8 ms a commit, 0.1 ms for the bridge), so the delay is the trip and the frame. Three steps: (1) the delay from a pointer move to the frame that shows it becomes a number any running app records and the inspect interface reads, so that it can be read from the owner's own canvas after they drag, with no synthetic input; (2) an element that follows a drag is moved by the interface thread in the frame of the pointer event, as scrolling already is, with the app told and still the one that decides where it ends (slider knobs, split dividers and dragged windows alike); a design to the coordinator before it is built; (3) the frame cost of the material while something moves over a still backdrop, measured on the Mac's GPU painter and cut if it is the larger part.

## Choice

Dragging: may an element follow the pointer on the interface thread, one step ahead of the app? Today a dragged window, slider knob or divider is placed by the app, so it trails the pointer by the trip to the app and back (about 2 frames with plain chrome on Linux, more when the app is slow). The proposed fix: an element declares that it follows a drag, and the interface thread draws it at the pointer at once, as scrolling already works; the app still gets every move and still decides where the element ends, and the element always ends exactly where the app put it. The cost is against D70 (a late frame rather than a frame the app has not produced): for one trip the element is drawn where the app is expected to put it, not where it has put it. It is the same kind of exception you accepted for typed keys (drawn at once; a field can opt into the app answering first). It is being built opt-in, with a switch in the desktop example so you can feel both.

1. Yes: opt-in per element, and our components (window chrome, slider, split view) opt in (Recommended)
2. Yes, but only where the delay is felt on macOS; on our OS the compositor moves windows and the components stay as today
3. No: keep D70 strict for drags; only cut the frame cost and the trip itself
4. Let me feel the switch in the canvas first, then decide

## Done when

- [ ] Pointer-to-frame delay of a drag recorded by any app and read through the inspect interface; the owner's canvas read after a drag, with the numbers
- [ ] A design for interface-thread drags read by the coordinator; then built: a dragged element is at the pointer's position in the first frame after the event, held by a check; press, release, cancel and the final position as today
- [ ] The material's frame cost on the Mac's GPU painter while a window moves, measured; cut if it is the larger part
- [ ] The workflow run read by the coordinator; landed on main; the owner confirms the feel

## Log

- 2026-12-18T02:43Z started
- 2026-12-18T03:02Z Step 1 on kit/t135-1. Changes kit-core (protocol: track event gains 'input', Batch gains 'input', Request::Drags; inspect op 'drags') and the backend (new drags.rs, range.rs, lib.rs, inspect.rs): the coordinator needs to type-check macOS, rebuild and restart the canvas when landing. JS: reconciler names the handled input in the next batch; canvas control op and 'kit-canvas drags'. First version asked the renderer for presentation feedback per commit and made the app fall behind (40 ms answers: 69 -> 475 ms); dropped, the display time comes from the frame's pacing (macOS) or its encoding. Recorded vs window_drag.py on Linux: plain 26 vs 29 ms, material 100 vs 104 ms, 40 ms answers 76-80 vs 71-83 ms. Cost: 40 ms answers 69.6-70.9 ms with the record vs 69.0-70.3 on main; plain 30.8-31.8 vs 28.0-31.8.
- 2026-12-18T03:18Z Step 2: design in kit/docs/proposals/interface-thread-drags.md on kit/t135-2 (docs only, no run). Not built.
- 2026-12-18T03:18Z Step 3 (Linux, CPU painter, window_drag bench, a window moving over the still wallpaper; median encode per frame, scale 1 / 2; remote runs 20261218-030859-a8be and 20261218-031350-88ef). Plain 9.7/17 ms, material A 42/100. Radius 8: 34.6/90, radius 48: 47/112. Saturation 1 and a fully opaque fill: no change (the blur is computed under an opaque fill). No shadow: about 2 ms less. Only the moving window in material: 26.4/74.6 (its own blur +17/+57, in proportion to its area: a quarter of the area 14.1/39.7). Only the still window in material, the plain one moving over it: 25.4/44.8 (it is blurred again whole, its backdrop unchanged); apart: 11.5/16.5. No profiler on the remote (no perf, not root).
- 2026-12-18T03:32Z Coordinator: read the design for interface-thread drags (kit/docs/proposals/interface-thread-drags.md on kit/t135-2) in full. Accepted as the thing to build: an element declares that it follows a drag (follow: handle, axes, within, step or stops, grab); the interface thread draws the app's latest placement plus only the travel the app has not answered yet, so the element is at the pointer in the frame of each input, never moves twice, and ends exactly where the app puts it; the app's code is unchanged. Built opt-in, first for the desktop example's windows (with a switch back to today's path so both can be felt) and the slider (knob and fill in the same frame, shown in a compare entry, not yet the component's default). Whether showing a place for one trip before the app has produced it is acceptable under D70 is the owner's call and is asked in the inbox; the typed-keys exception (D76's refinement) is the precedent. Step 3's Linux numbers noted: the material costs 42 ms a frame at scale 1 and 100 ms at scale 2 on the software painter against 10 and 17 plain, because every blurred region is copied and blurred again in full on every frame, also a still window the moving one passes over; four candidate cuts listed, none started until the Mac's numbers are read from the owner's session.
- 2026-12-18T03:32Z asked: Dragging: may an element follow the pointer on the interface thread, one step ahead of the app? Today a dragged window, slider knob or divider is placed by the app, so it trails the pointer by the trip to the app and back (about 2 frames with plain chrome on Linux, more when the app is slow). The proposed fix: an element declares that it follows a drag, and the interface thread draws it at the pointer at once, as scrolling already works; the app still gets every move and still decides where the element ends, and the element always ends exactly where the app put it. The cost is against D70 (a late frame rather than a frame the app has not produced): for one trip the element is drawn where the app is expected to put it, not where it has put it. It is the same kind of exception you accepted for typed keys (drawn at once; a field can opt into the app answering first). It is being built opt-in, with a switch in the desktop example so you can feel both. (1: Yes: opt-in per element, and our components (window chrome, slider, split view) opt in (Recommended); 2: Yes, but only where the delay is felt on macOS; on our OS the compositor moves windows and the components stay as today; 3: No: keep D70 strict for drags; only cut the frame cost and the trip itself; 4: Let me feel the switch in the canvas first, then decide)
