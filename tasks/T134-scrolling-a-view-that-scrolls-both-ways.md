---
id: T134
title: Scrolling: a view that scrolls both ways can pan freely (no direction lock), as an option; the canvas uses it
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-18
updated: 2026-12-18T02:47Z
---

## Goal

The owner, 2026-12-18: "For the canvas: when a view can be scrolling in both directions, we should have an option to not lock the scroll direction after it started so that it's possible to pan with the trackpad in both directions. Unless you think it would be better to have a whole other control for that." The coordinator's answer: an option on the scroll view, not another control, as AppKit and UIKit both have it (a scroll view's predominant-axis or directional-lock property); a separate pan-and-zoom view is a later thing, for when zooming is needed (Preview, Photos, a design canvas). A scroll view that can scroll on both axes gets a property: locked to the gesture's dominant axis (the default, as today and as lists, tables and text want) or free, where a trackpad gesture moves the content along both axes at once, the glide after the lift continues along the gesture's own direction, and each axis stretches and returns at its own edge. The canvas's stage uses free.

## Done when

- [ ] The property exists on the scroll view (TSX and the Rust interface), default locked; nothing that exists changes
- [ ] Free: a diagonal trackpad gesture moves both axes together, the glide keeps the direction, edges stretch per axis; held by conformance checks with recorded or scripted gestures
- [ ] The canvas's stage pans freely; shown in a canvas entry with both settings side by side
- [ ] The workflow run read by the coordinator; landed on main; the owner confirms the feel

## Log

- 2026-12-18T02:30Z started
- 2026-12-18T02:32Z Proposed names (object early): kit's <scroll> has no two-way form today (only vertical, or horizontal with 'horizontal'), so first a scroll that scrolls both ways: <scroll horizontal vertical> (both flags; 'horizontal' alone stays horizontal-only, none stays vertical), core Props.vertical beside Props.horizontal. The lock: panning="locked" | "free" on <scroll> (core Props.panning: Panning::Locked default | Free); it only matters for a trackpad or touch gesture over a scroll that scrolls both ways; wheel and keyboard unchanged. Where it locks today: the renderer's own gesture routing (runtime/scroll/x.rs and x/lock.rs, upstream behaviour, not a patch of ours, not the AppKit preset): the axis is picked from the opening motion once it reaches 1 pt (|dx| > |dy| horizontal if a horizontal viewport is under the pointer, else vertical) and kept for the whole gesture and its glide; the trackpad pan, rubber band and glide machinery is single-axis per gesture. Free needs a renderer patch (two-axis pan, stretch and glide). Branch kit/t134.
- 2026-12-18T02:36Z AppKit measured in the macOS test VM (akref --both, a 40x40 grid of 100 pt cells, scripted 120 Hz gestures with synthetic momentum; tests/bench/appkit gestures xy-*): LOCKED (AppKit's default) is decided per event, not per gesture: each event moves only its own dominant axis (a tie goes vertical), so a drag that starts vertical and turns horizontal moves y, then x (curve: x 55, y 182 of the finger's 82, 202); a diagonal (-6,-3) moves x only (240, 0). FREE (usesPredominantAxisScrolling off): both axes follow the finger exactly (curve: 82, 202; diagonal: 240, 120). Its glide is two independent per-axis glides, not one vector: a 2:1 diagonal flick's glide covered 448 by 177 pt, ratio 2.53 = 2^(4/3), what two cubic glides from 2:1 speeds give (one vector would keep 2.0); the slower axis stops first. At an edge in free mode AppKit's x overshot about 200 pt and jumped back in one frame (scripted momentum; not something to copy): we stretch and return per axis. Ours today: the renderer latches the first axis for the whole gesture and its glide (curve would move y only: 0, 202). Plan: free = both axes follow the fingers, each axis its own glide from its own release speed (as AppKit), its own stretch and return. Locked stays as is (the per-event switching AppKit does is a separate difference, not changed here).
- 2026-12-18T02:47Z Renderer patch written in a local copy of the fork at the pin (not pushed): El::free_pan on a scroll_xy viewport; a phased trackpad gesture that starts over it pans both axes (new runtime/scroll/free_pan.rs), each axis released through the per-axis elastic coast Tx::fling already uses, which now enters the shaped return when a glide crosses an edge. Kit: core Props vertical + panning (Panning::Locked default | Free), React vertical/panning, backend maps horizontal+vertical to scroll_xy with both bars and free_pan. Type-checks against the patched renderer (cargo check via a local path override, not committed).
