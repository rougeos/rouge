---
id: T134
title: Scrolling: a view that scrolls both ways can pan freely (no direction lock), as an option; the canvas uses it
status: done
owner: scrolling agent
area: kit
created: 2026-12-18
updated: 2026-12-22T00:15Z
---

## Goal

The owner, 2026-12-18: "For the canvas: when a view can be scrolling in both directions, we should have an option to not lock the scroll direction after it started so that it's possible to pan with the trackpad in both directions.

Unless you think it would be better to have a whole other control for that."

The coordinator's answer:
- an option on the scroll view, not another control, as AppKit and UIKit both have it (a scroll view's predominant-axis or directional-lock property);
- a separate pan-and-zoom view is a later thing, for when zooming is needed (Preview, Photos, a design canvas).

A scroll view that can scroll on both axes gets a property:
- locked to the gesture's dominant axis (the default, as today and as lists, tables and text want) or free,
- where a trackpad gesture moves the content along both axes at once,
- the glide after the lift continues along the gesture's own direction,
- and each axis stretches and returns at its own edge.

The canvas's stage uses free.

## Done when

- [x] The property exists on the scroll view (TSX and the Rust interface), default locked; nothing that exists changes
- [x] Free: a diagonal trackpad gesture moves both axes together, the glide keeps the direction, edges stretch per axis; held by conformance checks with recorded or scripted gestures
- [x] The canvas's stage pans freely; shown in a canvas entry with both settings side by side
- [ ] The workflow run read by the coordinator; landed on main; the owner confirms the feel

## Log

- 2026-12-18T02:30Z started
- 2026-12-18T02:32Z Proposed names (object early):
  - kit's <scroll> has no two-way form today (only vertical, or horizontal with 'horizontal'), so first a scroll that scrolls both ways:
  - <scroll horizontal vertical> (both flags; 'horizontal' alone stays horizontal-only, none stays vertical), core Props.vertical beside Props.horizontal.
  - The lock: panning="locked" | "free" on <scroll> (core Props.panning: Panning::Locked default | Free); it only matters for a trackpad or touch gesture over a scroll that scrolls both ways;
  - wheel and keyboard unchanged.
  - Where it locks today: the renderer's own gesture routing (runtime/scroll/x.rs and x/lock.rs, upstream behaviour, not a patch of ours, not the AppKit preset):
  - the axis is picked from the opening motion once it reaches 1 pt (|dx| > |dy| horizontal if a horizontal viewport is under the pointer, else vertical) and kept for the whole gesture and its glide;
  - the trackpad pan, rubber band and glide machinery is single-axis per gesture. Free needs a renderer patch (two-axis pan, stretch and glide).
  - Branch kit/t134.
- 2026-12-18T02:36Z AppKit measured in the macOS test VM (akref --both, a 40x40 grid of 100 pt cells, scripted 120 Hz gestures with synthetic momentum; tests/bench/appkit gestures xy-*):
  - LOCKED (AppKit's default) is decided per event, not per gesture:
  - each event moves only its own dominant axis (a tie goes vertical), so a drag that starts vertical and turns horizontal moves y, then x (curve: x 55, y 182 of the finger's 82, 202);
  - a diagonal (-6,-3) moves x only (240, 0). FREE (usesPredominantAxisScrolling off): both axes follow the finger exactly (curve: 82, 202; diagonal: 240, 120).
  - Its glide is two independent per-axis glides, not one vector: a 2:1 diagonal flick's glide covered 448 by 177 pt, ratio 2.53 = 2^(4/3), what two cubic glides from 2:1 speeds give (one vector would keep 2.0);
  - the slower axis stops first. At an edge in free mode AppKit's x overshot about 200 pt and jumped back in one frame (scripted momentum; not something to copy): we stretch and return per axis.
  - Ours today: the renderer latches the first axis for the whole gesture and its glide (curve would move y only: 0, 202).
  - Plan: free = both axes follow the fingers, each axis its own glide from its own release speed (as AppKit), its own stretch and return.
  - Locked stays as is (the per-event switching AppKit does is a separate difference, not changed here).
- 2026-12-18T02:47Z Renderer patch written in a local copy of the fork at the pin (not pushed): El::free_pan on a scroll_xy viewport;
  - a phased trackpad gesture that starts over it pans both axes (new runtime/scroll/free_pan.rs), each axis released through the per-axis elastic coast Tx::fling already uses, which now enters the shaped return when a glide crosses an edge.
  - Kit: core Props vertical + panning (Panning::Locked default | Free), React vertical/panning, backend maps horizontal+vertical to scroll_xy with both bars and free_pan.
  - Type-checks against the patched renderer (cargo check via a local path override, not committed).
- 2026-12-18T02:58Z Ready for review, not pushed: kit/t134 has 2 local commits (7c1a1b6 fixtures from AppKit, fa4db5b the feature).
  - The renderer change is kit/patches/rune/proposed/free-pan.patch (against e969bf6; checked to apply), for the coordinator to review and push to the fork;
  - then the pin moves to it and the branch can be pushed (its scroll_trace and view.rs use El::free_pan, so a run before that would fail at build).
  - Checked locally against the patched renderer: pan-both 12/12 PASS (free follows the fingers exactly, diagonal flick glide ratio 2.59 vs AppKit 2.52, corner flick stretches and returns x while y glides, vertical list unchanged);
  - scroll.replay 8 PASS + 1 KNOWN and mac-list headless 25 PASS unchanged; pan.live.locked/free PASS in a session;
  - canvas-control 0 failures (stage now one free two-way scroll); typecheck clean; entries snapshot at scale 1 and 2, 0 failed.
  - Known difference kept: AppKit locked picks the axis per event, ours per gesture.
- 2026-12-18T02:59Z Coordinator: the agent found that the direction lock is the renderer's own (it picks an axis after the first point of movement and holds it for the gesture and its glide; the same on macOS and Linux), and measured AppKit in the macOS test VM:
  - with free panning its glide is two separate glides, one per axis.
  - The renderer patch (a free-pan option on a two-way viewport, off by default) read by the coordinator and pushed to the fork's patched branch as 5132c7e.
  - The property is panning="locked" | "free" on a scroll that scrolls both ways, default locked. Next: the pin moves, the branch is pushed and its run read.
- 2026-12-18T02:59Z Fork commit 5132c7e pushed by the coordinator (identical to the local patch, checked by diff). Merged origin/main, pin moved (32d928b), proposed patch removed, kit/t134 pushed; waiting for the run.
- 2026-12-18T03:59Z Run 50213649121 on 32d928b (pin 5132c7e, main merged): all 16 jobs passed, macOS compile included. Conformance arm64 190 PASS 1 KNOWN against main's 188 + 1 (the +2 are pan.live.*).
  - The 35 scroll.* checks give the same numbers as main's last green run (50211631209), except scroll.mac-list.drawn, a live timing check (65 against 63 samples), passing in both. pan-both had been left out of run.py's default list;
  - fixed in a follow-up commit, run pending.
- 2026-12-18T04:15Z Run 50221280789 on 27b1529 (pan-both in the default list): arm64 and macOS passed (x86_64 behaviour-3 still running, does not decide).
  - Conformance arm64 runs pan-both: 12/12 PASS, plus pan.live.locked/free PASS. Ready to land; nothing marked done.
- 2026-12-18T04:18Z Coordinator: read the report on run 50221280789 on kit/t134 (the arm64 and macOS jobs passed; conformance 202 pass, 0 fail, 1 known; 34 of 35 existing scrolling checks give identical numbers with the new pin, the one that differs is timed in a real session and passes).
  - Stacked as one commit on kit/land38 with T126, T125 and the launcher's package (one conflict, two rows of a table in protocol.md, both kept); the Rust files and the lock are as on the tested branch.
  - The stack is on a run; the Mac module with the new pin is being built in the landing worktree for an off-screen render of the new entry before landing.
- 2026-12-18T05:04Z Landed on main (the stack ending at 47735a7b), on run 50226140545 of the same code, all 16 jobs passed, read by the coordinator.
  - The owner's canvas rebuilt from main (the renderer's pin moved to 5132c7e for T134) and reopened: 141 entries, every file loaded.
  - Rendered from main on the Mac's renderer, 133 entries, 0 failed, and the coordinator looked at this work's entries. Done is marked when main's own run has passed.
- 2026-12-18T05:24Z checked: The property exists on the scroll view (TSX and the Rust interface), default locked; nothing that exists changes
- 2026-12-18T05:24Z checked: Free: a diagonal trackpad gesture moves both axes together, the glide keeps the direction, edges stretch per axis; held by conformance checks with recorded or scripted gestures
- 2026-12-18T05:24Z checked: The canvas's stage pans freely; shown in a canvas entry with both settings side by side
- 2026-12-18T05:24Z Main's own run 50228891487 on the stack passed (16 jobs). Everything is done but the last item's second half: the owner's word on the feel.
  - The canvas's own stage is the two-way free scroll, which the owner asked about on 2026-12-18 and was told is in their canvas.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
panning="free" on a view that scrolls both ways is on main. It is off by default and held by the pan-both checks. The canvas stage uses it.
The owner tried it on 2026-12-18 and said "It mostly works", with faults at the edges. T220 fixed those.
