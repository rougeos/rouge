---
id: T220
title: Panning both ways: the behavior at the edges (stretch and return) is faulty
status: done
owner: scrolling agent
area: kit
created: 2026-12-18
updated: 2026-12-22T00:15Z
parent: T134
---

## Goal

The owner, 2026-12-18, on the canvas's stage, which pans freely in both directions since T134: "For the 'panning both ways' scroll. It mostly works, but I think we need an agent to look into the behavior at the edges, it's kind of buggy. (When rubber banding and such)".

## Choice

The two-way pan's edges are fixed and live in your canvas (restarted a moment ago).

Before: a drag that reached an edge stopped dead instead of stretching, the overshoot was kept as hidden travel (a dead zone coming back), and a corner did not move at all.

Now a pull past an edge or a corner stretches under your fingers as macOS does (17.5 pt against macOS's 17 for the same pull) and shrinks as soon as you turn back;

a flick back out of a stretch glides on into the content.

Your own 21 s of swirls replayed: 68 frames off the fingers before, 9 after (all at a lift).

Try it on the canvas stage.

Two things are yours to choose:

(1) an entry smaller than the stage now stretches when pulled, both ways; macOS's default stretches vertically always and horizontally only when the content is wider.

(2) Ordinary one-way lists have the same short flick-back from a stretch (it ends 71 pt in; macOS glides far on); unchanged so far.

1. Good as it is; leave the lists alone
2. Good, and give ordinary lists the same flick-back glide
3. Good, but content that fits should not stretch (or only vertically, as macOS)
4. Still off: I will describe it

## Answer

- 2026-12-21T02:53Z wrote: So it's much better than before. Let's do the macOS thing where it's only vertically, and I don't understand the question with the flickback glide. I want the same behavior, the same, the same values, and the same behavior between normal scroll views and dual axis scroll views. So we need to unify this. Also, the scroll, as it is today in the sidebar of the Canvas app. Still feels a little bit off compared to basic macOS. Let's do one more review of this.

## Done when

- [ ] What goes wrong at the edges of a view that pans both ways, found and named: each fault with the gesture that shows it, from the recording of the owner's own canvas and from scripted gestures, against AppKit's two-way scroll view in the macOS test VM
- [ ] Each fault fixed (a renderer change as a proposed patch for the coordinator, the rest in the framework), held by a conformance check; a view that scrolls one way is unchanged
- [ ] Run read by the coordinator, landed on main, the owner's canvas rebuilt; the owner confirms the feel

## Log

- 2026-12-18T23:27Z started
- 2026-12-18T23:38Z Fault 1 found (renderer, free_pan): a drag never stretches past an edge in free panning.
  - Headless (scroll_trace's two-way grid, 600x500 over 4000x4000, scripted 120 Hz gestures): a 240 pt pull past the left, top, right or a corner draws 0.0 the whole way;
  - ours stops dead at the edge (AppKit and our locked or one-way views stretch 17 pt for that pull). Only a glide that runs into an edge stretches.
  - Cause: free_pan_delta writes the stretched offset, but each frame's step clamps an axis at rest to its range (step_x_state, and the vertical step) because nothing marks the viewport as held, as a locked drag's TouchScroll::Dragging does.
  - A first fix (free_pan_hold, called from step_touch_scroll) gives 17.4 pt for the same pull and the return after the lift; working on the rest of the cases.
- 2026-12-18T23:49Z Faults found, before fixing (headless replay through scroll_trace's two-way grid with free panning; AppKit's NSScrollView with usesPredominantAxisScrolling off measured in the macOS test VM with the same scripted gestures).
  - F1 (renderer, the one the owner would feel): a drag that reaches an edge stops dead there instead of stretching.
  - Pulling 240 pt past the left edge with the other axis in range: AppKit stretches x to 17 pt while y follows the fingers exactly, then returns after the lift;
  - ours draws x 0.0 the whole way (y does follow). A pull past a corner: AppKit 17 and 17; ours nothing moves at all.
  - Worse, the pull is kept as hidden travel: fingers that go 200 pt out and turn back move nothing until they have come all the way back (a 200 pt dead zone), then the content jumps into motion;
  - AppKit's stretch shrinks as soon as they turn. A small entry that fits the stage both ways does not move under the fingers at all.
  - A glide into an edge does stretch and return, which is why it 'mostly works'.
  - The owner's own gestures (rec-56, the 21 s session of diagonal swirls at 10350 s) replayed against a 900x650 stage over a 1400x1000 entry: 68 frames where the content did not follow the fingers, by up to 74 pt;
  - with the fix, 9 frames, all at a lift (the glide starting).
  - Cause: free_pan_delta writes the stretched offset, but the frame step then clamps any axis that is not coasting back into range (step_x_state's clamp, and the vertical step), because nothing tells it fingers hold the viewport, as TouchScroll::Dragging does for a locked drag.
  - Measured and matching AppKit once fixed: catching a return (fingers down at -4.7 hold it, lift returns it), a change of direction while stretched, a new flick during a return, sliding along an edge.
  - F2 (a question, not changed): an axis whose content fits (the stage with a small entry) stretches in free panning on both axes once F1 is fixed (AppKit with elasticity allowed does the same).
  - AppKit's default (automatic) stretches vertically always and horizontally only when the content is wider; our one-way lists stretch on neither unless bounce-always is set.
  - Differences noted, not adopted: with scripted momentum AppKit does not stretch x in a glide into the left edge (it sits at the edge) while y stretches; ours stretches either axis;
  - and a content or window size change while stretched: AppKit holds the stale offset and jumps to the new edge on the lift, ours springs there.
  - Next: fix F1 as a proposed renderer patch, hold it with conformance checks.
- 2026-12-19T00:07Z Fixes, on kit/t220 (pushed; the run is next).
  - Renderer: kit/patches/rune/proposed/free-pan-edges.patch, against the pin 752c5e7, for the coordinator to review and push to the fork:
  - (1) free_pan_hold, asked first by step_touch_scroll, keeps both axes where the fingers put them while a free pan holds the view (F1), and moves the pan's origin when the content or view changes size while held;
  - (2) a lift that leaves an axis past its edge while the fingers move back towards the content starts the return at the speed that crosses the edge as a glide from the fingers would (found while checking F1: once a pull stretched, a flick back out of it returned to the edge and stopped 71 pt in, where AppKit glides on; F3; one-way lists do the same: 71 against AppKit's 1931 for the same flick, left unchanged and reported).
  - Proven on the remote build machine with a path override (not committed):
  - the new conformance checks pan.edge.pull, pan.corner.pull, pan.edge.reverse, pan.edge.catch, pan.edge.flick-in,
  - pan.corner.flick-in (tests/lib/pan_edges.py, AppKit fixtures in tests/data/scroll-edges) all pass with the patch (stretch 17.48 vs AppKit's 17; reverse within 1 pt of AppKit's stretch; caught at -4.65 and held; flick back glides 282 and 263 pt in)
  - and print KNOWN with the pinned renderer (0.0 stretch; corner flick-in stops 55 pt in);
  - scroll.replay (all 9 fixtures, same numbers as before) and pan-both's 12 earlier checks pass unchanged with the patch.
  - The owner's 21 s stage session replayed: frames off the fingers 68 (up to 74 pt) before, 9 (all on a lift) after. Framework: scroll_trace takes the grid's sizes and a size change during a gesture;
  - akref takes a document size, elasticity automatic, a resize, and records the horizontal knob; docs/scrolling.md 'Both ways: at the edges'.
- 2026-12-19T00:26Z Workflow run 50415749720 on 393b1ecb (arm64 + macOS) passed, 0 failed: the six new pan.edge/pan.corner checks print KNOWN with the pinned renderer, as intended;
  - scroll.replay and pan-both's earlier checks pass. With the proposed patch (remote, path override) all six pass (FIXED), and scroll-replay and pan-both are unchanged.
  - Once the pin carries free-pan-edges.patch, remove KNOWN from tests/lib/pan_edges.py. Questions of taste for the owner are in the report.
  - Finished; handing back to the coordinator.
- 2026-12-19T00:27Z Coordinator: the proposed renderer patch reviewed (the hold reached only while a free pan holds that viewport; the return's start speed and its bisection checked by hand) and pushed to the fork: patched at ecae9f02, tag pin-2026-12-18e.
  - The agent moves the pin on kit/t220, removes the KNOWN marks and runs the workflow; landing goes with the next renderer-side landing so that the owner's canvas restarts once.
  - For the owner, when it is in the canvas: whether an axis whose content fits should stretch (it does now, both ways), and whether one-way lists should get the same flick-back glide (71 pt today against AppKit's 1,931 for the same flick).
- 2026-12-19T00:28Z Coordinator pushed the patch to the fork (ecae9f02, pin-2026-12-18e).
  - On kit/t220: merged origin/main, moved the pin to ecae9f02 (kit/Cargo.toml's nine lines, Cargo.lock), recorded the patch in kit/patches/rune/README.md and removed it from proposed/, removed the KNOWN marks so the six edge checks must pass, docs/scrolling.md updated.
  - Commit 3849cd8b; workflow run next. Now taking a short look at where the flick-back glide loses speed.
- 2026-12-19T00:38Z Flick-back distance (bounded look): no speed is lost after the edge is crossed.
  - Trace of pan.edge.flick-in at the new pin: the return starts at 1887 pt/s, crosses at about 1616 pt/s, and the next frames move at 1509, 1458 pt/s;
  - the coast takes over from the crossing speed, less one frame of the spring's decay (about 7%).
  - That crossing speed matches a release speed of about 2200 pt/s gliding through the 150 pt of finger travel that the 11 pt stretch stands for (inv_rubber_band).
  - The fingers reach about 5000 pt/s at the lift (43 pt in the last 8.3 ms), but the release is measured as the trackpad's average (Release::Average), as for every glide (scroll.launch.default fits it), which gives about 2200 for this ramp.
  - So the 282 pt (against my estimate of about 530, which assumed 3000 pt/s) comes from the release measurement plus the 150 pt of travel the glide pays for, not from the hand-over.
  - A shorter debit (letting the glide start from the edge with the release speed: about 450 pt) is a choice of physics, not a fix;
  - AppKit's 1094 came from its own synthesized momentum and is not the reference. No patch proposed.
- 2026-12-19T00:58Z Run 50418218913 on 3849cd8b (pin ecae9f02, main merged): arm64 and macOS passed, conformance 0 failed;
  - the six edge checks pass (pan.edge.pull/reverse/catch/flick-in, pan.corner.pull/flick-in), scroll.replay as before (regrab-bounce still KNOWN under T098).
  - The x86_64 jobs came with the pin move: build, conformance, unit-pictures and behaviour-1 passed, behaviour-2 was still running when read. Ready for the coordinator to land.
- 2026-12-19T01:05Z Landed on main as 5a8ecf50 with the renderer's pin at ecae9f02 (branch run 50418218913 read by the agent: arm64 and macOS green, the six edge checks required and passing).
  - Mac module rebuilt at the new pin (259 s), the owner's canvas and Tasks app reopened (healthy, 215 entries; recording rec-59 with the stage's offsets).
  - Every entry rendered on the Mac before and after the pin move: 428 of 430 pictures identical, the two that differ are the motion loops, which always do.
  - The feel under a real trackpad is the owner's to judge.
  - Flick-back distance: no speed is lost at the edge (the agent's trace); the release speed is the usual trackpad average, so a longer glide would be a change of physics, the owner's choice.
- 2026-12-19T01:05Z asked: The two-way pan's edges are fixed and live in your canvas (restarted a moment ago).
  - Before: a drag that reached an edge stopped dead instead of stretching, the overshoot was kept as hidden travel (a dead zone coming back), and a corner did not move at all.
  - Now a pull past an edge or a corner stretches under your fingers as macOS does (17.5 pt against macOS's 17 for the same pull) and shrinks as soon as you turn back;
  - a flick back out of a stretch glides on into the content. Your own 21 s of swirls replayed: 68 frames off the fingers before, 9 after (all at a lift).
  - Try it on the canvas stage.
  - Two things are yours to choose: (1) an entry smaller than the stage now stretches when pulled, both ways; macOS's default stretches vertically always and horizontally only when the content is wider.
  - (2) Ordinary one-way lists have the same short flick-back from a stretch (it ends 71 pt in; macOS glides far on); unchanged so far.
  - (1: Good as it is; leave the lists alone; 2: Good, and give ordinary lists the same flick-back glide; 3: Good, but content that fits should not stretch (or only vertically, as macOS); 4: Still off: I will describe it)
- 2026-12-21T02:07Z reworded: The two-way pan's edges are fixed and live in your canvas (restarted a moment ago).
  - Before: a drag that reached an edge stopped dead instead of stretching, the overshoot was kept as hidden travel (a dead zone coming back), and a corner did not move at all.
  - Now a pull past an edge or a corner stretches under your fingers as macOS does (17.5 pt against macOS's 17 for the same pull) and shrinks as soon as you turn back;
  - a flick back out of a stretch glides on into the content. Your own 21 s of swirls replayed: 68 frames off the fingers before, 9 after (all at a lift).
  - Try it on the canvas stage.
  - Two things are yours to choose: (1) an entry smaller than the stage now stretches when pulled, both ways; macOS's default stretches vertically always and horizontally only when the content is wider.
  - (2) Ordinary one-way lists have the same short flick-back from a stretch (it ends 71 pt in; macOS glides far on); unchanged so far.
  - (1: Good as it is; leave the lists alone; 2: Good, and give ordinary lists the same flick-back glide; 3: Good, but content that fits should not stretch (or only vertically, as macOS); 4: Still off: I will describe it)
- 2026-12-21T02:53Z answered: So it's much better than before. Let's do the macOS thing where it's only vertically, and I don't understand the question with the flickback glide.
  - I want the same behavior, the same, the same values, and the same behavior between normal scroll views and dual axis scroll views. So we need to unify this.
  - Also, the scroll, as it is today in the sidebar of the Canvas app. Still feels a little bit off compared to basic macOS.
  - Let's do one more review of this.
- 2026-12-21T03:06Z started
- 2026-12-21T03:09Z Round 2 started (owner's answer of 2026-12-21): (1) content that fits: the macOS rule;
  - (2) one behavior and one set of values for one-way and two-way views;
  - (3) one more review of a plain list's feel against AppKit.
  - Reading the renderer at the pin (51400f37) first: the one-way trackpad path is runtime/scroll/trackpad.rs + touch.rs (TouchScroll, its Coast step), the free two-way pan is free_pan.rs + the elastic coast of fling.rs (step_elastic_coast).
  - Same stretch, return, glide curve and release, but two separate code paths with at least two real differences so far: the flick back out of a stretch (free_pan.rs through_entry, absent from touch.rs's Fling) and where a glide stops (fling.rs:168 stops at 10 pt/s, touch.rs:621 at 1 pt/s).
- 2026-12-21T03:14Z Checks first: tests/lib/pan_same.py (conformance group pan-both). scroll.same.<gesture> runs each gesture over a one-way list, a free two-way view and a locked two-way view of the same length and requires the same vertical offsets within 0.01 pt at every frame;
  - pan.fits.small/small-flick/wide hold the macOS rule for content that fits. With the pinned renderer (remote run): the locked two-way view equals the one-way list on every gesture;
  - the free two-way view differs on 9 of 16:
  - the flick back out of a stretch (one-way ends 71 pt in, two-way 282), a caught return let go (1.71 pt apart),
  - every glide's end (0.27 to 0.31 pt: the two-way glide stops at 10 pt/s, the one-way at 1), and pan.fits.small/small-flick fail (an entry smaller than the stage moves sideways by 11 and 17 pt).
  - Proposed renderer patch written: kit/patches/rune/proposed/one-scroll-path.patch (for the coordinator to review and push to the fork once proven; proving it on the remote build machine now with a path override).
- 2026-12-21T03:18Z Feel review: the owner's newest recording (rec-65, sidebar gestures; its offsets are not recorded, only the events) shows the main difference.
  - 29 of its 77 lifts are push-and-stop strokes: the hand slows to 1 pt per event before lifting and macOS sends no momentum, so a native list (which starts its glide only on the system's momentum events) stays where the fingers left it;
  - ours launches from the finger average (newest weighted 0.2, whose memory still holds the fast part of the stroke) and drifts on a median 34 pt, up to 170 pt.
  - Over all of the owner's recordings: 435 of 2,853 lifts (15%), median 22 pt, p90 63 pt. Second: a touch during a glide. macOS marks the touch with the momentum's end event;
  - a native list stops there (its offset does not change until the new drag, in every case seen);
  - ours stops only at the next began or may-begin event, 40 to 110 ms later (median about 60 ms), and measured on our own drawn offsets it slid a median 3 pt and up to 40 pt more.
  - Matching AppKit within measurement:
  - tracking 1:1 under the fingers, event-to-screen delay (ours about 43 ms in the sidebar, AppKit about 44 ms to its target frame), the launch of a clean flick, the glide curve and its natural end, the stretch while pulled (96% of frames within 1 pt),
  - the return after a lift while stretched ((s0 + 0.31 u t) e^(-12.5 t), u the finger average capped at 20,000 pt/s: 38 returns, a within 4%), a glide into an end (deepest 0.009 u at 76 ms; ours 0.00912 u at 80 ms), and a second flick during a glide (AppKit does not add the glide's speed; nor do we).
- 2026-12-21T03:23Z Feel review, first finding acted on: a stroke that slows to a stop under the fingers drifts on in ours where a native list stays put. macOS starts its momentum (and so a native list its glide) only when the fingers still move at the lift;
  - ours glides whenever the 0.2-weighted average is over 40 pt/s, and that average still carries the fast part of the stroke.
  - On 868 of the owner's real lifts, ours glided after 190 where macOS sent no momentum (median drift 27 pt, up to 204);
  - a rule 'no glide when the last movement before the lift is under 100 pt/s' agrees with macOS on 95% (11 such drifts left, all but one under 20 pt; 33 missed glides, all but four under 20 pt).
  - Added to the proposed renderer patch as ScrollPhysics::min_lift_speed (100 in the native list's preset, one named value, both one-way and two-way pans through VelocityTrack::release_for).
  - Check: scroll.lift.stays / scroll.lift.glides (tests/lib/scroll_lift.py, fixture tests/data/scroll/lifts.json: 80 of the owner's lifts, numbers only, made by tests/bench/scroll_lift_fixture.py).
  - Running the checks with the pin and with the patch on the remote build machine.
- 2026-12-21T03:30Z For the coordinator, ready to review and push to the fork: kit/patches/rune/proposed/one-scroll-path.patch (branch kit/t220-scroll, against the pin 51400f37; note in kit/patches/rune/README.md, 'Scrolling: one path for every view, and when a lift glides').
  - It (1) gives one-way views the flick-back glide out of a stretch through one shared function (lift_speed), (2) routes the one-way coast through the free pan's step_elastic_coast with one trackpad stop (1 pt/s on both),
  - (3) starts a caught-and-released return as every still hold does, (4) makes a free pan stretch horizontally only when the content is wider (vertically always: AppKit's default), (5) adds ScrollPhysics::min_lift_speed (100 pt/s in APPKIT_NATIVE).
  - Proven on the remote build machine with a path override: all 16 scroll.same.* checks, pan.fits.*, scroll.lift.* pass (FIXED), and scroll-replay, mac-list's headless checks, pan-both's earlier checks pass unchanged;
  - with the pin they print KNOWN. Once it is on the fork I move the pin on kit/t220-scroll and remove the KNOWN marks.
  - Docs: kit/docs/scrolling.md ('When a lift glides', 'A plain list against AppKit, under the owner's fingers', 'One behavior, one way or both' with the table of content that fits).
- 2026-12-21T03:43Z Lift rule numbers corrected (my earlier count read one recording three times) and extended with the owner's newest recording since the canvas reopened: 735 lifts, macOS sent momentum after 550.
  - Before: 81% agreement, 130 drifts (median 24 pt, up to 204). With 'no glide when the last movement is under 100 pt/s' on top: 94%, 9 drifts (one over 20 pt), 38 missed glides (three over 20 pt).
  - The sidebar's own gestures since the owner's remark (103 lifts): 71% before (30 drifts, median 34 pt, up to 170), 93% with the rule (none left; 8 missed glides, all under 20 pt).
  - The sidebar's frames are not recorded (its list, testID canvas-list, is not in KIT_SCROLL_RECORD_KEYS).
- 2026-12-21T03:52Z Workflow run 50721698123 on d57b6ce2 (kit/t220-scroll, arm64) passed: build, unit-pictures, conformance, both behaviour shards.
  - With the pinned renderer the new checks print KNOWN (scroll.same.* where the paths differ, pan.fits.small/small-flick, scroll.lift.stays); with the proposed patch they pass (remote build machine).
  - Later commits on the branch are docs only (4aa72475).
  - Not fixed, reported: a touch during a glide stops ours on the next finger event, 41 to 110 ms after macOS's momentum-end event that stops a native list (median 3 pt further, up to 40);
  - the event-to-screen tail (18% of frames two refreshes late); a vertical stroke starting horizontal scrolls nothing (7 of 2,447).
  - Handing back to the coordinator.
- 2026-12-21T03:54Z The coordinator read the proposed renderer patch whole and pushed it to the fork: 65f15ce8 on patched, tag pin-2026-12-21d (on the toplevel patch and the selection shape).
  - The agent moves the pin and removes the PATCH marks; the Mac module is rebuilt when its run is green.
  - One-way views keep the opt-in until the owner says; fingers touching during a glide, the late-frame tail and the direction-lock case become follow-up notes.
- 2026-12-21T03:57Z Pin moved to 65f15ce8 (pin-2026-12-21d) on kit/t220-scroll after merging main (head 76c5f642): proposed patch file and KNOWN marks removed, README records the pin, follow-up note at the end of scrolling.md, canvas-list in the default record keys.
  - Waiting for the workflow run (the pin move adds x86_64 and macOS).
- 2026-12-21T04:32Z Run 50724637324 on 76c5f642 (pin 65f15ce8) passed, all 16 jobs including x86_64 and macOS: scroll.same 16 PASS, pan.fits 3 PASS, scroll.lift 2 PASS, no FIXED left; scroll.replay.regrab-bounce KNOWN as before (T098).
  - Pictures:
  - 866 in common with main's last green run (71412c3a), none differs by a byte;
  - the 4 new ones are T207's selection pictures from the merge;
  - against main's run of 8924970c (in progress, 582 in common) none differs either.
  - Ready for the coordinator to land.
- 2026-12-21T04:33Z Landed on main (signed, 527f969b) from 76c5f642; run 50724637324 read by the coordinator: every job green. The Mac module is being rebuilt at the new pin; the owner's canvas is reopened on it afterwards, recording the sidebar's frames too.
  - The agent ran a format check on the Mac, which made rustup install the pinned toolchain in the home folder (1.4 GB); it removed it at once. The coordinator checked: only the two toolchains that were there before remain. To be told to the owner.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
Two-way panning stretches and returns at its edges as a native Mac view does. One-way and two-way views share one path and one set of values.
On main as 5a8ecf50 and 527f969b, held by the pan.edge, scroll.same, pan.fits and scroll.lift checks.
The owner's next remark on the feel at an edge became T331.
Not fixed, and noted in kit/docs/scrolling.md: a touch during a glide stops later than on macOS.
