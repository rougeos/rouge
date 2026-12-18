---
id: T135
title: Drags follow the pointer without the trip through the app: measured on the Mac, then moved to the interface thread
status: in-progress
owner: drag agent
area: kit
created: 2026-12-18
updated: 2026-12-18T02:43Z
parent: T115
---

## Goal

The owner, 2026-12-18, on the desktop example in the canvas: "There's a fairly big delay when dragging a window (inside the fake desktop) on mac. Any way we can improve that?" What is known: a drag's position goes pointer event, worker thread, the app's handler, a React commit, back to the interface thread, the next frame; on Linux with the CPU painter that is 2.3 frames behind the pointer with plain chrome and far more with the translucent material (T115). The app's own part is small on the owner's Mac (read from the live canvas: 0.8 ms a commit, 0.1 ms for the bridge), so the delay is the trip and the frame. Three steps: (1) the delay from a pointer move to the frame that shows it becomes a number any running app records and the inspect interface reads, so that it can be read from the owner's own canvas after they drag, with no synthetic input; (2) an element that follows a drag is moved by the interface thread in the frame of the pointer event, as scrolling already is, with the app told and still the one that decides where it ends (slider knobs, split dividers and dragged windows alike); a design to the coordinator before it is built; (3) the frame cost of the material while something moves over a still backdrop, measured on the Mac's GPU painter and cut if it is the larger part.

## Done when

- [ ] Pointer-to-frame delay of a drag recorded by any app and read through the inspect interface; the owner's canvas read after a drag, with the numbers
- [ ] A design for interface-thread drags read by the coordinator; then built: a dragged element is at the pointer's position in the first frame after the event, held by a check; press, release, cancel and the final position as today
- [ ] The material's frame cost on the Mac's GPU painter while a window moves, measured; cut if it is the larger part
- [ ] The workflow run read by the coordinator; landed on main; the owner confirms the feel

## Log

- 2026-12-18T02:43Z started
