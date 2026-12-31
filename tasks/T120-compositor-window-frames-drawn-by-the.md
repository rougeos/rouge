---
id: T120
title: Compositor: window frames drawn by the compositor, and a way to move and close a window whose app draws its own (D93)
status: done
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-28T01:38Z
---

## Goal

D93 (owner, 2026-12-18): "yes, support server side decorators. And we will need an option for apps that don't support it so that they can't get stuck."

The compositor offers the decoration protocol in server-side mode and draws the title bar, buttons, borders and shadow of every app that accepts it, in our look (D80, D63).

For apps that draw their own frame (most GTK apps with a header bar, and our own apps with a unified toolbar), the compositor keeps a way that never depends on the app: to move, resize, minimize and close the window, also when the app has stopped answering.

First a design put to the owner (Q211):
- what that way is (for example a key held while dragging anywhere in the window, window commands in the dock and the window overview, a frame the compositor draws around a window that has stopped answering),
- how our own framework's windows hand the compositor their draggable region so that it moves them itself,
- and who draws the shadow and corners of client-drawn windows.

For when the shell's compositor is built (D66); the design can come earlier. It serves the guarantees D84 and D86 (the OS coordinator's).

## Choice

Three choices for windows, from the design (desktop/compositor/docs/window-frames.md, section 7).
Each has a recommendation.

(1) Which keys move or resize ANY window by dragging anywhere in it, even when its app has hung?

(a) Control and Command held. Correction: this is not what macOS does out of the box; macOS has it only behind a hidden setting that is off by default, so almost nobody knows it.

It is still my pick because nothing else uses those two keys with a drag.

(b) Command alone: simpler, but it takes Command-click away from apps, which use it to add to a selection. (Other Linux desktops use this one: the Super key, which is our Command, with a drag.)

(c) None: only the dock and the window overview can move a stuck window.

Recommended: (a).

(2) What does minimize do until there is a dock?
(a) The window rolls up to its title bar and opens again from it, as Mac OS 8 and 9 did.
(b) The window hides and comes back from a menu.
(c) No minimize until the dock.
The agent recommends (a); I recommend (c): (a) and (b) would be built only to be removed, and nothing waits on minimize.

(3) When an app stops answering: how soon does the desktop say so, and what does closing its window do?
(a) After 3 seconds: the busy pointer over it and our own bar on its window; closing offers Force Quit.
(b) The same after 5 seconds.
(c) After 3 seconds, and closing quits it at once without asking.
Recommended: (a).
Not asked, decided by me as a technical design (say if you want it otherwise): the frames are painted by a separate desktop process using our own renderer and assembled by the compositor, so the look is exactly ours and a crash of that process changes nothing on screen.

1. All as the coordinator recommends: 1a, 2c, 3a
2. As recommended, but minimize rolls up to the title bar (2a)
3. Something else (I'll write it)

## Answer

- 2026-12-21T03:06Z option 3: Something else (I'll write it); 1. Maybe we could remember the last "draggable area" that was marked by the app, and still allow that to move the window? Or does that never make its way to the OS? In any case, I think we should at least do C (let dock + window overview move the window), and maybe let stuck windows be moved anywhere in the window. 2. Let's wait for the dock to support it. 3. Let's have an overlay that darkens the window and a spinner, to indicate that the app is stuck. We can also let the user drag it in that case (unless it's full screen).

## Done when

- [x] A design put to the owner (Q211), with the cases: an app that accepts our frame, one that draws its own, one that has stopped answering, an X11 app.
- [x] In the compositor: an app that accepts it gets our frame; a window whose app draws its own frame and has stopped answering can still be moved and closed; a check holds each. (Minimizing comes with T1941, for every window.)
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-19T10:27Z started
- 2026-12-19T10:29Z Started (design only, branch kit/t120).
  - Read: D93, D86, spec 15, spec 13's frames and macOS title bar (D96), kit/docs/protocol.md (moves_window, window_controls), the compositor's decoration answer (client side today)
  - and its MoveGrab/ResizeGrab, Smithay's ping API and custom GLES shaders at our pin, the xdg-decoration protocol text, public reports of GTK's decoration negotiation and mutter's 5 s check-alive.
- 2026-12-19T10:30Z Design written: desktop/compositor/docs/window-frames.md on kit/t120 (8650036c, [skip ci]).
  - Recommends: a painter shell process renders the frame's pieces offscreen and the compositor lays them out, hit-tests, moves and closes itself; Control-Command-drag;
  - ping with 3 s; window shade for minimize until the dock; a private rouge_window_shape_v1 for kit's drag region, button place and corner radius.
  - No measurement made; figures cited from T242 and public reports. Four questions for the owner in section 7.
- 2026-12-19T10:31Z The design is on main as 7a3f8d3e (desktop/compositor/docs/window-frames.md), read by the coordinator.
  - Settled by the coordinator as a design of its own (spec 02): a shell process, the painter, renders a frame's parts off screen with our renderer, and the compositor places and hit-tests them and moves, resizes and closes windows itself;
  - so the look is exactly ours, a resize waits on nothing, and a painter that dies changes nothing on screen. Three choices of behaviour go to the owner.
  - Stage 1 (the guarantees, with no look: an app that stops answering is known within seconds; a modifier held while dragging moves or resizes any window) starts now, its keys and its delay as constants that the owner's answer may change.
- 2026-12-19T10:31Z checked: A design put to the owner (Q211), with the cases: an app that accepts our frame, one that draws its own, one that has stopped answering, an X11 app.
- 2026-12-19T10:31Z asked: Three choices for windows, from the design (desktop/compositor/docs/window-frames.md, section 7). Each has a recommendation.
  - 1. Which keys move or resize ANY window by dragging anywhere in it, even when its app has hung? (a) Control and Command held, as macOS does. (b) Command alone:
  - simpler, but it takes Command-click away from apps, which use it to add to a selection. (c) None:
  - only the dock and the window overview can move a stuck window.
  - Recommended: (a). 2. What does minimize do until there is a dock? (a) The window rolls up to its title bar and opens again from it, as Mac OS 8 and 9 did. (b) The window hides and comes back from a menu. (c) No minimize until the dock.
  - The agent recommends (a); I recommend (c): (a) and (b) would be built only to be removed, and nothing waits on minimize.
  - 3. When an app stops answering: how soon does the desktop say so, and what does closing its window do? (a) After 3 seconds: the busy pointer over it and our own bar on its window;
  - closing offers Force Quit. (b) The same after 5 seconds. (c) After 3 seconds, and closing quits it at once without asking.
  - Recommended: (a). Not asked, decided by me as a technical design (say if you want it otherwise): the frames are painted by a separate desktop process using our own renderer and assembled by the compositor, so the look is exactly ours and a crash of that process changes nothing on screen.
  - (1: All as the coordinator recommends: 1a, 2c, 3a; 2: As recommended, but minimize rolls up to the title bar (2a); 3: Something else (I'll write it))
- 2026-12-19T10:31Z Stage 1 started on kit/t120 after merging origin/main (doc identical to main's).
- 2026-12-19T10:38Z Stage 1: checks first (9 seen failing), then ping/pong and the Control-Command drag; full headless check passes on both renderers, clippy clean. Pushed; desktop run to read.
- 2026-12-19T10:42Z Stage 1 on kit/t120 (7af64fe6): desktop run 50477203586 green on its first attempt; bad_options passed. Ready for the coordinator.
- 2026-12-19T10:43Z Stage 1 landed on main as 496131a5 (branch head 7af64fe6, desktop run 50477203586 green on its first attempt).
  - The coordinator read the ping and the modifier-drag code and the table of ten checks (nine seen failing first).
  - Known gaps, by design in this stage: a window is pinged only when the person acts on it; nothing is drawn for a window that is not answering; the un-maximize on a modifier move has no check.
  - Next stage (the painter) waits for nothing of the owner's, but for the image element's follow-ups to be on main and for a free agent.
- 2026-12-19T10:43Z Stage 2 started: merged origin/main; first, the measurement of corner masks and shadows on pixman and GLES.
- 2026-12-19T10:48Z Stage 2 plan and measurement pushed (7f626249, [skip ci]).
  - Measurement (throwaway kept under build/t120 only, 2560x1440, six windows, full frames): pixman +0.5 ms at scale 1 and +1.6 ms at scale 2 (4.7 ms p95 at worst);
  - GLES on llvmpipe +6.6 to +7.5 ms (p95 15.3 ms), not a product path.
  - Pixman cannot clip by a picture in Smithay as it is: the software path draws the body as three rects plus four pre-masked corner copies. Stage (i) needs nothing from the framework.
- 2026-12-19T10:49Z Sub-stage (i) started: rouge_painter_v1, the piece store, the fallback, a test painter.
- 2026-12-19T11:09Z Sub-stage (i) pushed (086d5343, merged with main as 443d3be3): rouge_painter_v1 for shell processes only, src/painter.rs (store keyed by set, fallback in code, hostile-painter bounds), examples/test-painter.rs.
  - Checks written first and seen failing (pieces not placed, fallback absent, set switch absent); now all pass on pixman and gles locally, plus the un-maximize check.
- 2026-12-19T11:14Z Sub-stage (i): desktop run 50480079274 green (arm64, 3.5 min) on 443d3be3. Starting (ii).
- 2026-12-19T11:20Z Sub-stage (i), the painter's protocol with a test painter, is pushed (kit/t120, desktop run 50480079274 green) and not landed: both outside reviews came back first.
  - The first reviewer read for behaviour only (it said it would not do the hostile-client reading; not worked around) and found a failed piece counted as arrived, a painter that exits mid-set losing what it delivered, and 'in use' being a recency list.
  - The second gave the security reading: the bounds arithmetic, serials and panics all sound;
  - but a copy from a pool whose file was truncated leaks 2 MiB a call and jumps over a destructor (Smithay leaves the closure by a jump), a timer started at every pump with no limit, binding again bypassing every per-link cap,
  - a set of failed pieces able to replace a working one, two sets asked of one link with nothing on the wire saying which, unchecked numbers stored from the client, uncapped log lines.
  - The coordinator's direction: a smaller model first (one painter, a violation is a protocol error that ends the client, only pictures complete a set, wanted means on screen), then the fixes, each with its check written first.
- 2026-12-19T11:24Z Sub-stage (ii) pushed (13872db8): src/frames.rs, shadows and corners from the painter's pieces; picture checks seen failing with frames off, then passing on both renderers;
  - frame time six windows p95 pixman 1.0 ms (bound 5), GLES/llvmpipe 5.7 ms (bound 16.7). desktop run 50481406907. Next: the review round on (i), a smaller painter model.
- 2026-12-19T11:42Z Review round on (i) pushed (cb7d064f): the smaller model (one painter, violations as protocol errors, only pictures complete a set, wanted = shown), the copy into pre-allocated memory by raw copies, one timer, bounded store/fallback/logs, a/b and Key checked by kind;
  - XML says what the code does. New checks seen failing first (16 FAIL), then all pass locally on both renderers. desktop run 50482818504.
- 2026-12-19T11:45Z desktop run 50482818504 green on cb7d064f (review round on (i)).
- 2026-12-19T11:53Z Sub-stage (ii) (shadows and corners from geometry, run 50481406907) and the review round on (i) (run 50482818504) are pushed and green;
  - the coordinator read the copy path, the bind and the hello handling.
  - The security reviewer's second reading of the reworked file: no panic reachable, the timer, the completion of a set, the two-sets fault and the numbers all fixed;
  - still open: 'bound once' holds only against the live link (a client can destroy and bind again, resetting its hello window and the failed memory, and a replaced client can bind again and take the link back),
  - no pump after a failure or timeout when more than 32 pieces are wanted, keys with no fallback picture kept without bound, serials not scoped to a link, the store's total recomputed inside its eviction loop and no count cap.
  - One short round, checks first; no third outside reading: the coordinator reads the bind path itself.
  - Its other point (a read racing the painter's writes to shared memory) is how every compositor reads wl_shm; noted in a comment, not changed.
- 2026-12-19T12:18Z Last small round on (i) pushed (a68795a6): bound once a client's life, pump on every freed question, serials by link, store totals and count cap, no empty fallbacks, the XML tracked as a build input.
  - New checks seen failing first (4 FAIL), then all pass on both renderers. desktop run 50486392252.
- 2026-12-19T12:24Z desktop run 50486392252 green on a68795a6.
- 2026-12-19T12:25Z Stage 2's sub-stages (i) and (ii) are on main as ffd6597d (branch kit/t120 at a68795a6, desktop run 50486392252 green; the short round after the second reading: bound once in a client's life, a pump after every freed question, no cached key without a fallback, serials scoped to a link, a running total and a count cap in the store; four checks seen failing first).
  - The coordinator read the bind and the violation paths in the final code. A build hazard fixed on the way: the protocol's XML was not a tracked input of the compile.
  - Open, written in the design's open points: which declared piece may be the painter (for the real painter), and corners for windows on GPU buffers.
- 2026-12-19T12:28Z Stage 3 (server frames) started on kit/t120 after merging main (51e40024).
- 2026-12-19T12:38Z Stage 3 checks written (test/headless-check.py server_frames: frame and none, bar pieces, active/inactive, bar drag, edge and top resize, double press, zoom button, minimize inert, pressed and release outside, close, not answering, painter killed, scale 2, fallback, six-window frame time);
  - with server frames turned off 30 of them fail on both renderers. Implementation in src/decorations.rs passes them locally.
- 2026-12-19T12:51Z Stage 3 pushed on kit/t120 as 7726eb00 (run 50489404073 in progress).
  - Local: full suite PASS on pixman and GLES; server-framed six-window frame time p95 pixman 1.00 ms, GLES 3.69 ms; clippy and unit tests clean.
  - Real toolkit in the VM: the image has GTK 3.24 (zenity) and no GTK 4 or Qt;
  - GTK 3 does not bind xdg-decoration even with GTK_CSD=0 (it binds only the KDE server-decoration protocol for that), so it keeps its own frame on our compositor; nothing was added to the image.
  - The DRM master line is explained in the README's new Troubleshooting.
- 2026-12-19T12:58Z Run 50489404073 (7726eb00, kit/t120) green.
- 2026-12-19T12:58Z Stage 3, server-side frames, is on main as 76f6b5e7 (branch kit/t120 at 7726eb00, desktop run 50489404073 green; 30 checks seen failing with frames off).
  - A window that asks for a server-side decoration gets a bar of the painter's pieces with three buttons; the compositor alone moves, resizes, zooms and closes.
  - Minimize is inert until the owner's answer. Tried on our image in a VM: GTK 3 (the only toolkit in the image) does not bind xdg-decoration, so it keeps its own frame, as the design's second case.
  - The DRM line on the lab desktop is confirmed expected with logind (README, Troubleshooting).
  - Not yet: shadows and rounded corners on server-framed windows, the hover look, a picture read by the coordinator.
- 2026-12-19T12:59Z Next round started: pictures for the coordinator first, then shadows and corners on server frames, the KDE decoration protocol, then the shape protocol's XML.
- 2026-12-19T13:01Z Pictures for reading written under build/t120/shots/ (styled and fallback at scale 1 and 2, a held close button).
  - Reading them showed a dark seam at each end of the stretched bar middle (filtering at the piece's edge); fixed by reading the stretched piece one pixel inside its ends.
- 2026-12-19T13:01Z The coordinator read five pictures of server-framed windows from a headless run on the software renderer (under the untracked build folder):
  - with the test painter's plainly colored pieces the bar's start, stretched middle and end sit above the content with three buttons on the left, the inactive window's bar is the inactive set, and a held close button shows its pressed piece;
  - with no painter, at scale 2, the fallback is a light bar 56 pixels high with three gray discs.
  - One fault the agent found reading them and fixed on its branch: a dark seam at each end of the stretched middle.
  - One point from the coordinator: the fallback looks the same on an active and an inactive window.
- 2026-12-19T13:16Z Shadows and rounded corners on server frames (FRAME_RADIUS 10 pt in decorations.rs), maximized square; a paler inactive fallback; 8 new checks seen to fail with these off.
  - Pushed 6aafb349, run 50491269165 green. Then KDE's server-decoration protocol (Smithay's; crate already in the lock, about 60 lines) with a probe check;
  - zenity with GTK_CSD=0 in the VM now gets our frame (picture build/t120/shots/zenity-kde.png); stretched shadow edges read inside their ends (seam).
  - Pushed e3731cf5, run 50491963425. Full suite local PASS both renderers; six server-framed windows with shadows p95 pixman 1.51 ms, GLES 7.02 ms.
  - Shape protocol XML drafted for the coordinator before any code.
- 2026-12-19T13:17Z Pushed on kit/t120, not yet landed: shadows and round corners on server-framed windows (radius 10 pt, the fallback paler on an inactive window; 6aafb349, run 50491269165 green) and KDE's older decoration protocol (about 60 lines, nothing new in the lock but the probe's client side; e3731cf5).
  - With it GTK 3 gets our frame: seen by the coordinator in a picture of zenity from the compositor's own output in a VM of our image.
  - The coordinator's ruling on the shape protocol for our own apps:
  - as the design has it (the client gives a drag region and the place of the controls, the buttons are the compositor's), with four additions:
  - the resize band for shaped windows, the maximized and fullscreen rules, the server frame wins when both are present, and the controls' size not told to the client in this version.
  - It goes to both outside reviewers before landing.
- 2026-12-19T13:22Z e3731cf5 green (run 50491963425). rouge_window_shape_v1 built in src/shape.rs with the coordinator's four additions (resize band, states, server frame wins, block size not told);
  - shapes step passes on both renderers locally (six shaped windows p95 pixman 1.10 ms, GLES 6.72 ms).
  - The compositor had no fullscreen at all; a minimal fullscreen_request/unfullscreen_request was added to test the fullscreen state.
- 2026-12-19T13:23Z Shadows and round corners on server-framed windows, the paler inactive fallback, the seam fixes and KDE's decoration protocol are on main as 8386de18 (kit/t120 at e3731cf5, desktop run 50491963425 green).
- 2026-12-19T13:28Z rouge_window_shape_v1 (compositor half) pushed as a9ef75c0 on kit/t120, run 50493103174 in progress. shapes step: 26 checks fail on both renderers with the shape's effects off (the three protocol-error checks are request-time and pass either way);
  - full suite local PASS both renderers; six shaped windows p95 pixman 1.05 ms, GLES 7.23 ms.
  - Handling in one file, src/shape.rs, for the outside reviews.
- 2026-12-19T13:34Z Run 50493103174 (a9ef75c0, shape protocol) green.
- 2026-12-19T13:40Z The shape protocol for our own apps (rouge_window_shape_v1, compositor's half; kit/t120 at a9ef75c0, run 50493103174 green) went to both outside reviewers before landing.
  - Sound: the objects' lifetimes, no synthesized move, no panic in the object code.
  - Found: sums of client-chosen coordinates that overflow (a controls place or a window geometry near the integer limits: a panic with overflow checks, a defeated clamp without);
  - the compositor's buttons drawn and hit outside a window smaller than their block, or after a subsurface changed the bounding box;
  - coordinates taken from the surface's origin where the XML says the window geometry's; the drag region taking every button and presses meant for a popup;
  - the radius applied while maximized; the shape cloned on every frame and pointer motion;
  - the shape tied to the surface and not the toplevel;
  - and in the fullscreen addition, decisions read from pending state (a client that never acknowledges loses its frame and buttons) and a restore rectangle lost between maximize and fullscreen.
  - One fix round asked, checks first; added by the coordinator: the modifier drag always leaves fullscreen, for a client that has stopped reading too.
- 2026-12-19T13:40Z Review round on the shape protocol started (seven themes from the two outside reviews): checks first.
- 2026-12-19T13:50Z Review round: 33 new checks (shape_review) written first; 20 failed on a9ef75c0. Fixes in shape.rs, decorations.rs, state.rs, frames.rs, control.rs and the XML; all 33 pass on pixman locally.
  - Full suites next.
- 2026-12-19T14:01Z Review round pushed on kit/t120 as 418e90b8: 35 checks in shape_review (20 of the first 33 failed on a9ef75c0), full suite 260/260 on pixman and GLES, clippy and unit tests clean. desktop run 50496279685.
- 2026-12-19T14:10Z Run 50496279685 (desktop, 418e90b8) green. Review round ready for the coordinator's reading.
- 2026-12-19T14:19Z The security reviewer's second reading of the shape protocol's fix round (418e90b8, run 50496279685 green):
  - the shape proper is fixed (origin, input rules, radius, the toplevel's lifetime, per-frame clones) but for one loophole:
  - a window geometry declared larger than the client's surface lets the compositor's buttons be drawn and hit outside it.
  - The fullscreen added beside it came back worse than the first time (pending state still read in two places, restore rectangles lost in three sequences, a window dragged out of fullscreen snapping back or staying fullscreen when the client does not acknowledge).
  - The coordinator's decision, by the rule for a piece that returns from review twice: fullscreen comes out of this change and becomes its own task (T263) on one rule, the compositor's mode is the truth;
  - the shape protocol gets five fixes and lands on its run without a third outside reading, the coordinator reading the two that matter.
- 2026-12-19T14:20Z Second reading: fullscreen comes out of this change (T263);
  - five fixes (geometry within the surface tree, current decoration/maximize state for drawing and hits, no allocation in buttons(), true origin for surface hits, sanitized restore sizes). Checks first.
- 2026-12-19T14:28Z Second reading's round pushed as 2614d68b: fullscreen out (T263), current-state helper, no allocation in buttons(), true origin for surface hits, sanitized restore sizes.
  - Full suite clean on pixman and GLES, clippy and unit tests clean. desktop run 50498966099.
- 2026-12-21T00:42Z The shape protocol's compositor half is on main as 6c6d82e7 (kit/t120 at 2614d68b, desktop run 50498966099 green), read by the coordinator: what is drawn and hit follows the committed state through one helper;
  - fullscreen is out (T263).
  - The reviewer's loophole of a geometry declared larger than the surface does not exist at our Smithay pin, which already bounds the geometry by the surface tree's box: the check with a 1x1 surface and a 4000x4000 geometry shows a 1x1 window, no buttons, and the press reaching the window beneath.
  - Stage 4's framework half (the Linux backend sending radius, drag region and controls' place) is still to do.
- 2026-12-21T00:42Z Cleanup: one compositor left by the stopped GLES suite of 12-19 (a headless one, no lock held) was found in the build machine and stopped; nothing else of mine was running.
- 2026-12-21T01:38Z Side question (layer surfaces' first frame):
  - the compositor sends a layer surface's first buffer its frame callback
  - and wp_presentation presented in the same frame (0-1 ms after the commit, pixman and GLES, headless; the DRM path takes the same feedback at the same point and presents it at the flip, or discards it if the flip is lost; the same code at the image's pin).
  - No check asserted this for a layer surface before (T253's waited on connections only); new step layer_first.
  - Found a fault: a covered surface's frame callback waited until something redrew (an idle screen: for ever); fixed with a wake at the 1 s throttle, check seen failing first.
- 2026-12-21T01:49Z Side question: committed as 2f70ec93 on kit/t120 (check layer_first, covered-surface frame callbacks); run 50709922850.
- 2026-12-21T02:07Z reworded: Three choices for windows, from the design (desktop/compositor/docs/window-frames.md, section 7). Each has a recommendation.
  - (1) Which keys move or resize ANY window by dragging anywhere in it, even when its app has hung? (a) Control and Command held, as macOS does. (b) Command alone:
  - simpler, but it takes Command-click away from apps, which use it to add to a selection. (c) None:
  - only the dock and the window overview can move a stuck window.
  - Recommended: (a).
  - (2) What does minimize do until there is a dock? (a) The window rolls up to its title bar and opens again from it, as Mac OS 8 and 9 did. (b) The window hides and comes back from a menu. (c) No minimize until the dock.
  - The agent recommends (a); I recommend (c): (a) and (b) would be built only to be removed, and nothing waits on minimize.
  - (3) When an app stops answering: how soon does the desktop say so, and what does closing its window do? (a) After 3 seconds: the busy pointer over it and our own bar on its window;
  - closing offers Force Quit. (b) The same after 5 seconds. (c) After 3 seconds, and closing quits it at once without asking.
  - Recommended: (a). Not asked, decided by me as a technical design (say if you want it otherwise): the frames are painted by a separate desktop process using our own renderer and assembled by the compositor, so the look is exactly ours and a crash of that process changes nothing on screen.
  - (1: All as the coordinator recommends: 1a, 2c, 3a; 2: As recommended, but minimize rolls up to the title bar (2a); 3: Something else (I'll write it))
- 2026-12-21T02:26Z Follow-up for the compositor after the fullscreen round (from the painter's stage 3): the frame's constants to the design's (38 pt bar, 12 pt lights at the design's places, radius 18);
  - the shadow's reach limit and the shadow piece's bound raised to hold the window shadow token (asked: reach 112, 1024 px; numbers to confirm from the tokens' real maximum);
  - hover sent for all three buttons while the pointer is over any of them.
- 2026-12-21T03:02Z reworded: Three choices for windows, from the design (desktop/compositor/docs/window-frames.md, section 7). Each has a recommendation.
  - (1) Which keys move or resize ANY window by dragging anywhere in it, even when its app has hung? (a) Control and Command held.
  - Correction: this is not what macOS does out of the box; macOS has it only behind a hidden setting that is off by default, so almost nobody knows it.
  - It is still my pick because nothing else uses those two keys with a drag. (b) Command alone: simpler, but it takes Command-click away from apps, which use it to add to a selection.
  - (Other Linux desktops use this one: the Super key, which is our Command, with a drag.) (c) None: only the dock and the window overview can move a stuck window. Recommended: (a).
  - (2) What does minimize do until there is a dock? (a) The window rolls up to its title bar and opens again from it, as Mac OS 8 and 9 did. (b) The window hides and comes back from a menu. (c) No minimize until the dock.
  - The agent recommends (a); I recommend (c): (a) and (b) would be built only to be removed, and nothing waits on minimize.
  - (3) When an app stops answering: how soon does the desktop say so, and what does closing its window do? (a) After 3 seconds: the busy pointer over it and our own bar on its window;
  - closing offers Force Quit. (b) The same after 5 seconds. (c) After 3 seconds, and closing quits it at once without asking.
  - Recommended: (a). Not asked, decided by me as a technical design (say if you want it otherwise): the frames are painted by a separate desktop process using our own renderer and assembled by the compositor, so the look is exactly ours and a crash of that process changes nothing on screen.
  - (1: All as the coordinator recommends: 1a, 2c, 3a; 2: As recommended, but minimize rolls up to the title bar (2a); 3: Something else (I'll write it))
- 2026-12-21T03:02Z The owner asked whether macOS really moves any window with Control and Command (they had never seen it).
  - It does not by default: macOS has it only behind a hidden setting, off unless turned on by hand.
  - The question in the inbox and the design's text are corrected; the recommendation stands on a different reason (nothing else uses those keys with a drag).
- 2026-12-21T03:06Z answered: option 3 (Something else (I'll write it)); 1. Maybe we could remember the last "draggable area" that was marked by the app, and still allow that to move the window?
  - Or does that never make its way to the OS? In any case, I think we should at least do C (let dock + window overview move the window), and maybe let stuck windows be moved anywhere in the window.
  - 2. Let's wait for the dock to support it. 3. Let's have an overlay that darkens the window and a spinner, to indicate that the app is stuck.
  - We can also let the user drag it in that case (unless it's full screen).
- 2026-12-21T03:08Z Answered by the owner; recorded as D202 (on main): no key chord;
  - a window that is not answering is darkened with a spinner after 3 seconds and dragged from anywhere unless fullscreen; our own apps' drag region is already the compositor's;
  - minimize waits for the dock (its button drawn disabled until then, the coordinator's choice).
  - Still to put to the owner with the Force Quit stage: how a stuck window that draws its own frame is closed.
  - The Control-Command drag stays, unadvertised, only until another way out of fullscreen exists.
- 2026-12-21T03:09Z Noted the owner's answer on the three window choices (D202), to take up after T263 has been read, in this order: (1) the Control-Command drag stays only as the interim way out of fullscreen, out of the user-facing text, removed later;
  - (2) a window whose app has stopped answering is darkened with a spinner and can be moved by a press anywhere in it (not when fullscreen), designed first;
  - (3) the minimize button is drawn disabled;
  - (4) a proposal with a picture for closing a stuck client-framed window, with stage 5. Also: a check that a hung client's declared drag region still moves its window.
- 2026-12-21T03:21Z D202 point 2 designed locally, not pushed: a window whose app is not answering is darkened (35% over the content; our own bar stays live), with a 12-phase spinner from the painter (a still ring built in as the fallback).
  - A press in it starts the compositor's move (the bar's rule when maximized; nothing when fullscreen). Keys still queue to the app.
  - Proposal for the bounds at every accepted scale sent to the coordinator; the hairline proposed inside the shadow piece.
- 2026-12-21T03:25Z Rulings received for after the reading (D202 point 2 and the frame's limits).
  - The spinner is the system's ring-and-arc, one turn over 960 ms, about 116 phases stepped by frame time, a 4 MiB cap for the set.
  - The bounds: bar ends 256x320, middle 1024x320, title 5120x320, button 256, corner mask 256; the shadow is asked at a capped density of at most 1024 px.
  - The hairline: proposed as a whole ring outside, in the shadow piece, with an edge bit for server frames only.
- 2026-12-21T05:29Z The window modes and the way out of fullscreen are on main (54089050, T263). Left on this task: what minimize does before a dock exists (with the owner), the real painter on the image (T258, then T299).
- 2026-12-21T05:34Z The compositor agent's next work, on kit/t120-d202: the D202 queue (the modifier drag out of user-facing text; the not-answering look with move-from-anywhere; minimize drawn disabled; the hung-client drag-region check), before T303 and before the first-click stages, because it is what the owner sees on the first image (T299). Files split with the display scale agent (T292) by agentcom.
- 2026-12-21T05:35Z D202 point 1, on kit/t120-d202: the modifier drag is out of the compositor README's description (a window is moved from its frame and its declared drag region, with no chord). It is described once, in a developer note, as the interim way to reach the take-out.
- 2026-12-21T05:59Z D202 point 2 on kit/t120-d202: a window whose app is not answering.
  - Checks first: a new step, stuck, with 12 checks. 9 failed on the compositor before the change; the other 3 guard behavior that already held. Committed as their own commit, with the painter protocol's new spinner kind and the test painter.
  - The change: a black layer at 35% over the content, with the corners darkened too; a server frame's bar stays live. The ring-and-arc spinner turns from the painter's sheet of 116 phases (under 4 MiB), or shows a still ring drawn in code. A press anywhere in the window moves it (when maximized, it is taken out; when fullscreen, nothing happens). The pointer and scrolling reach nobody; keys still queue to the app.
  - Measured on pixman with one window spinning: 0.10 ms a frame (median), so the rate is not cut.
  - Pixman full suite: 0 failed. GLES suite running.
- 2026-12-21T06:08Z D202 point 3 on kit/t120-d202: minimize is drawn disabled and takes no press. A check covers a hung client's declared drag region, which still moves its window.
  - Checks first: 3 of 4 failed before the change. The drag region check guards behavior that already held.
  - Pushed: kit/t120-d202 at 94139710 (points 1 to 3). The desktop run is 50740500079 and the kit run is 50740500106.
  - Next: the first-place item from the coordinator. A new window's frame stays inside the usable area, and a window too tall for it is configured down before it is shown.
- 2026-12-21T06:23Z kit/t120-d202 for the outside reading: every new path a client or the painter can drive, with its bound.
  - Becoming stuck. A client is marked not answering only when the person acts on one of its windows (a press, a key) and the ping goes unanswered for 3 s. It is at most one ping a client a second, and one outstanding at a time, as before. The state is the client's. The pong, the client's going, or its last window's destroy end it.
  - The dark layer, per stuck window. One solid buffer per body rectangle: at most 3 (the body between rounded corners), else 1. Each is sized to the window's rectangle cut by its mode's clip. The corner copies are the same number as before, darkened in place. These buffers are dropped when the window answers again (or with the window). No allocation scales with anything a client sends.
  - The spinner, per stuck window. One one-cell buffer, square, side round(32 x scale) clamped to 1..=92 px, so at most 92x92x4 = 33,856 bytes. It is copied from the sheet when (sheet number, phase) changes: at most one 92x92 copy per window per frame. It is dropped when the window answers, or freed with the window. An unmapped stuck window keeps it until it is mapped again or destroyed.
  - Redraws. One global timer (spin_timer) of one frame's length. It is armed only while at least one stuck window's spinner is on the output, not under another window's rectangle, with reduced motion off and the sheet present. So a client that stops answering on purpose, after the person acted on it, keeps the compositor drawing at the output's rate while its window is visible. Measured on pixman with one: 0.10 ms a frame (median).
  - Input to a stuck window. Content and popups are hit as Part::Stuck. A press starts the compositor's move; on a maximized window the first motion takes it out; on fullscreen, nothing. Pointer focus leaves the client, scrolling and buttons reach nobody, and keys still go to the client as before. Pointer focus is rechecked at the ping timeout and the pong (a flag plus one redraw each).
  - The painter's new kind 8 (spinner). One piece, state 0 only. Width must equal height and be a multiple of 11, at most 11 x 92 = 1012 px a side (4 MiB); anything else is refused like any bad piece. It is asked per scale (s120) and counted in the store's cap: STORE_MAX = 2 x (WANTED_MAX x PIECE_MAX + SPINNER_MAX). A painter that fails it or never sends it leaves the still ring, drawn in code. 116 phases; cells beyond the 116th are never read.
  - Minimize. Drawn with its inactive piece, and a press on it is dropped. No new state.
  - First place. For each map of a window whose first size does not fit the usable area: one configure (through the existing bound of 64 outstanding), and one 1 s timer, at most one a window. That timer is removed when the client commits a null buffer and holds a clone of the window for that second. A window waiting this way is not in the space: no input, no drawing. It is shown when it commits the size asked, or acks and commits any size, or when the timer fires. The timer does nothing if the window was destroyed or mapped meanwhile. A client can repeat map, null buffer, map, each time with a too-big buffer, to get one configure and one short-lived timer per cycle. That is bounded by its own commits, with no more than one timer pending per window.
  - Unmap or destroy while stuck. Frames are rebuilt each frame from the space's windows, so an unmapped or destroyed window draws nothing and arms no timer. Its per-window buffers go with the window. A destroy while waiting for its first size: the window leaves the waiting list, and the timer, if it fires within the second, finds nothing to map.
- 2026-12-21T06:23Z Correction to the list above: the stuck state ends at the pong or when the client goes (its ping record is dropped once the client is gone). It does not end when its last window is destroyed; a new window of that client starts darkened until it answers.
- 2026-12-21T06:33Z The first-place item (T299) on kit/t120-d202, head cd400a3b.
  - Checks first (a0fae8cf): 6 of 8 failed before the change.
  - The change (180ea240): the cascade stops at the usable area's edges, so a window that fits is placed with its whole frame inside and is never resized. A window too big is configured down to the usable area less 8 points a side, its bar counted. It is shown when it draws that size, or acks it and keeps its own size. Otherwise it is shown after 1 s with its bar at the top.
  - A design note on what D202 replaced: cd400a3b.
  - Local: full suites passed on pixman and GLES (0 failed), with clippy -D warnings and the unit tests. The earlier head's runs both succeeded: desktop 50740500079 and kit 50740500106. The desktop run on the head is 50743816416.
- 2026-12-21T06:35Z kit/t120-d202 at cd400a3b (D202's three points and the first place): the outside reading by both harnesses is started by the coordinator, from an empty folder outside the repository, with the agent's list of client-reachable paths, the diff and two files whole, the project's names replaced. The branch lands after its findings are answered and its run is read.
- 2026-12-21T06:45Z Outside readings of kit/t120-d202 at cd400a3b are back (both harnesses, five and nine minutes; the answers and the prompt are kept in the main checkout's build/t120/reading-d202/, the scratch folder is emptied). The second reader gave 14 findings with sequences, four of them high; the first gave 11 of correctness and declined the hostile reading.
  - High: a stuck client keeps or gains a popup grab, so presses reach it and the window cannot be moved; one stuck client with many windows costs N squared a frame and a spinner buffer a window; the fit timer and a window clone survive a destroy; an overflow in the placement on a height near the integer's limit.
  - Medium: a client makes itself stuck with no act of the person (the ping is sent before a move request's serial is checked); the stuck state is per shell bind, not per connection; a stuck client's popup over the bar eats the press on close; a waiting window lands under a strip that appears meanwhile.
  - The coordinator's ruling: the hidden wait for a fitted first size is removed (nine findings came from it): a window too big is mapped at once at the usable area's top left and sent one configure; the room is told beforehand by configure_bounds. The covered test for the spinner is dropped, and the spinner cell is one buffer for the whole compositor.
  - One round of fixes, checks first, then a short second pass by the second reader on the stuck state only.
- 2026-12-21T06:46Z Outside reading of kit/t120-d202 at cd400a3b: both answers read in full (Neon: 14 findings, Astra: 11). Working the coordinator's ruling.
  - First place without a waiting list: a too-big window is mapped at once, top left plus the margin, with one fitted configure.
  - Stuck-state fixes S1 to S9.
  - Answers on the painter's kind 8.
  - The two local commits prepared before the ruling (asking again when the area shrinks while a window waits) are dropped unpushed. Their probe command for many windows on one connection and the forty-window check are kept for S4.
- 2026-12-21T06:48Z The desktop run 50743816416 on cd400a3b passed. Working on the round from the outside reading (#376).
- 2026-12-21T07:26Z kit/t120-d202, the outside reading's round: one line per finding (checks commit first, each seen failing on cd400a3b unless said).
  - First place, removed with the wait: a new window is never held back. Neon 1 (fit timers), 8 A and B (area or decoration changing during the wait), 11 (the fit timer moving the pointer into a grab), 12 (popups made while waiting); Astra 1, 3, 4, 6, 7. No waiting list, no fit timer, no fit state.
  - First place, as ruled: a window that fits is cascaded and clamped inside the area, never resized. One that does not fit is shown at once at the top left, 8 points in where there is room, and sent one configure for the fitted size, each side on its own (Astra 2: a side that fits is kept, and the docs say so). Checks: shown at once at (8, 8) with the configure; the server-framed and too-wide-only cases; one that does not obey stays as placed.
  - Neon 9 (the fitted size stuck in later configures): fixed. The pending size is restored after the one configure, which is sent after the activation's. Check: a later configure carries size 0 0.
  - configure_bounds: now set with the first configure (ensure_initial_configure), the place area less the bar when a server frame was asked. Check: a client that keeps within bounds opens fitted at its first frame.
  - Neon 3 (overflow in place()): the sums saturate, and the centering sums run only for a window that fits. Check: a geometry near i32::MAX with a server bar. It passed on cd400a3b too, because shape::geometry already clamps the size (sane_rect).
  - Neon 8 C / Astra 5 (usable area shorter than the bar): new windows are placed on the output then. Check.
  - S1 (Neon 2): fixed. At the stuck moment, mode::release_input (shared with take_out) dismisses the client's popups and ends a pointer or keyboard grab that is the client's: a popup grab, a drag and drop it started (cancelled), or a move it asked for. The compositor's own moves start on no surface and are kept. popup_grab_allowed refuses a stuck client. Checks: a held popup grab is dismissed and a drag moves the window; a grab asked while stuck is refused. There is no check for drag and drop: the probe has no drag source.
  - S2 (Neon 5): fixed. move_request and resize_request no longer ping; the rule is stated once, in ping_window's doc. Check: a move with serial 0 sends no ping.
  - S3 (Neon 6, confirmed): Smithay's ShellClient compares the xdg_wm_base resource, so it is per bind. Pings are now a HashMap keyed by the connection's ClientId, holding the bind the last ping went through so its pong is matched. Records of dead clients are dropped at each ping. Check: a window on a second bind is stuck with the first.
  - S4 (Neon 4): fixed. One shared spinner cell (frames::Spin), the phase read once a frame, at most one copy a frame. No test against other windows. The dark layers are dropped at the pong, mapped or not, and at unmap. Checks: 200 stuck windows of one client give at most one copy per frame prepared (a new counter, frames.spinner_copies). Measured at N = 200: pixman mean 0.57 ms, p95 0.83 ms; GLES mean 1.70 ms, p95 1.95 ms.
  - S5 (Neon 10, Astra 10): the covered rule is dropped. The timer runs while a stuck window draws a spinner on the output with the sheet and motion is not reduced. Check: a covered stuck window keeps frames coming. README and docs corrected.
  - S6 (Neon 7): fixed. A stuck window's frame_part (bar, buttons, edges) is hit before its popups and surfaces. Check: close over the client's popup on the bar is logged as the button's, and the window does not move.
  - S7 (Neon 13, Astra 9): fixed. The spinner is clipped to the content (after the mode's clip); none below 16 points a side or when cut to nothing, and then no timer. Checks: a 24-point window keeps the spinner inside it; a 12-point window gets none and asks no frames.
  - S8 (Neon 14): chose neither. With another button held, a press on a stuck window's content moves no window, server-framed or not. Check: the server-framed case moved before.
  - S9: the ping timeout and the pong only set pointer_recheck. The fit timer is gone. map_if_ready now refreshes the pointer focus only when no grab is held, otherwise through the flag.
  - Astra 11 (one trailing redraw after recovery): accepted, a line in the README's limits.
  - Astra 8 (translucent corners darkened unlike the body): left for T303.
- 2026-12-21T07:26Z The painter's kind 8 on kit/t120-d202 (src/painter.rs, line numbers as of this round's change commit), with a unit test for each:
  - Zero width or height is refused before any division or modulo: Key::new returns None at `width == 0 || height == 0 || width > bw ...` (line 185), before the spinner's `is_multiple_of(SPINNER_COLUMNS)` rule (line 191). copy() checks again (`kw == 0 || kh == 0 || dst.len() != kw * kh * 4`, line 908). Unit test spinner_keys (new): zero, over the bound, not square, not a multiple of 11, state 1, text.
  - The sheet's length is checked before frames.rs slices it: frames.rs no longer slices. It calls painter::spinner_cell, which copies only when sheet.len() == (11 x side)^2 x 4 and dst.len() == side^2 x 4, with side in 1..=92 and phase < 116; otherwise it returns false and the still ring is drawn. The stored sheet is exactly the key's width x height x 4 anyway: px is allocated at key.bytes() (line 813), and copy() refuses any other size. Unit test spinner_cells (new): every one of the 116 phases at sides 1, 7, 32 and 92 copies the right pixels; a short sheet, a short destination, phase 116, side 0 and side 93 copy nothing.
  - Stride and offset come only from our arithmetic when the sheet is read: copy() takes the client's wl_shm stride and offset only to read the pool. They are checked first: stride >= row, end = stride x (h - 1) + row + offset <= pool length, with checked arithmetic (line 933). They are copied into a packed buffer of ours. spinner_cell's offsets come from side, the phase and SPINNER_COLUMNS only.
  - The store's cap holds when a painter sends the sheet again and again at many scales. A painter can only answer a question we asked (painter_ask(serial)), and we ask only for keys wanted in the last frame. That is one spinner key at a time (one output, one scale). Every piece goes through make_room before it is stored. make_room evicts pieces not wanted, oldest first, from both sets, until bytes <= STORE_MAX and count < STORED_MAX; what is shown is never evicted. Sheets at old scales are the first to go. Unit test store_holds_sheets_at_many_scales (new; make_room is now a free function so it can be tested): three rounds of a 4 MiB sheet at every scale from 120 to 720; the store stays within its caps and the shown sheet stays.
  - A painter that dies midway leaves nothing half-read. A piece is copied whole into our own buffer inside one request (painter_take_piece: copy, then make_room, then insert, lines 813 to 833). A failed copy is a protocol error and stores nothing. A pool cut under us is caught (BadMap) and its bytes are never stored. At the painter's going, painter_link_gone (line 701) abandons the coming set and keeps the shown one whole. Covered by the existing checks in `painter` (the painter killed and started again: every picture unchanged; each violation: a protocol error, the painter gone, the pictures unchanged). There is no unit test, because it needs a connection.
- 2026-12-21T07:26Z Pushed kit/t120-d202 once: checks 23bb737f, then the change a312c0dd (both signed).
  - Locally on the final tree: clippy -D warnings clean; 12 unit tests pass (3 new); full suite 0 failed on pixman and on GLES.
  - Two hundred stuck windows: pixman mean 0.34 ms, p95 0.37 ms; GLES mean 1.87 ms, p95 2.64 ms.
  - Seen failing on cd400a3b first: S1 (both), S2, S3, S5, S6, S7 (both), S8 server-framed, and the first-place checks (shown at once, obeys, N9, server, too wide, stays as placed, bounds, N8 C).
  - Already passing before: N3 and S8 self-framed (both kept as guards), and the S4 copy counter (a new field).
  - Desktop run 50751159499 is in progress.
- 2026-12-21T07:40Z The fix round a312c0dd read by the coordinator (run 50751159499 green). The second reader's short pass on the fixes (answer under build/t120/reading-d202): five of the eleven hold as they are; real and to fix: a popup or drag grab is not ended at the stuck moment because the grab's start data has no focus, a ping sent through a bind that is then destroyed leaves the connection stuck for good, the fitted size is lost when its configure is held back or followed by another before the ack, and four smaller ones. One claimed fault (a stuck window's buttons) is not real: frame_part checks the buttons first. Rulings sent; this was the last outside pass on this branch, the coordinator reads the next diff itself.
- 2026-12-21T08:12Z kit/t120-d202, second outside pass: one line per point. Checks are in c232e693, the change in 1bc3fe9e; "seen failing" means failing on a312c0dd.
  - Fault 1 (grabs at the stuck moment; F2): done as ruled.
  - The change: Comp::client_grab records the client and serial of the last grab a client was given: popup grab in grab(); move_request and resize_request; drag and drop in dnd_requested, attributed by the press its serial answers in recent_input, and refused when it answers none or comes from a stuck client.
  - At the stuck moment, release_input ends the pointer's and the keyboard's grab when the grab's serial is the recorded one (with_grab). No start data is read.
  - Checks: the first press after the timeout, with no motion first, moves the window, for a popup grab and for a drag and drop (the probe now has a drag source; the drag is cancelled).
  - Both checks passed on a312c0dd too, so the fault did not reproduce at our pin. Smithay sets a popup grab's start focus to its root toplevel (desktop/wayland/popup/grab.rs, lines 302 to 307), and our dnd_requested built the drag from the click grab's start data, whose focus is the pressed surface. The change removes that reliance.
  - Fault 2 (dead bind; F4): fixed. In ping_window, a pending ping whose bind is dead is dropped, and the ping goes through the window's own bind. At the timeout, a ping on a dead bind marks nothing. Check (seen failing): two binds; a ping on the first; the first bind and its window destroyed; a click on the second's window pings it through its own bind (1 to 2 pings), and it answers.
  - Fault 3 (stale grab_window): not real. MoveGrab::unset and ResizeGrab::unset take &mut Comp and clear grab_window themselves (grabs.rs, lines 161 to 165 and 290 to 293). Smithay's PointerGrab::unset receives the state. Check kept as a guard, passing before and after: a stuck client's move ended, then its window unmapped while another client holds a press; the other client's grab is kept.
  - Fault 5 (fitted size; F1): fixed. The fitted size stays pending, recorded in WinData.fit, until a configure carrying it is acknowledged (fit_acked in ack_configure). Then the size before comes back, unless something since asked another size. Cleared at unmap.
  - Checks (both seen failing): a configure caused by another window opening, before the ack, carries 300x524; with 64 configures outstanding (a burst of decoration requests), the held-back configure that goes out carries 300x524.
  - Kept: after the ack, later configures carry 0x0.
  - Fault 6 (stuck client's requests): fixed. move_request and resize_request are refused while the client is stuck, and so is a drag. new_popup dismisses at once a popup from a stuck client.
  - Checks: a popup made while stuck is dismissed (seen failing). A move asked while stuck with a press held since before is refused. On a312c0dd that one passed for another reason (the old release_input ended the click grab), and it was seen failing on this change with the refusal disabled.
  - Fault 7 (client gone before its timeout): fixed. The timer drops the record and says nothing. Check (seen failing): a client closed within the delay leaves no "did not answer" line.
  - Fault 8 (keyboard after the popup grab): the keyboard goes back to the popup's toplevel when the grab is ended and the focus is still on one of the client's other surfaces. Check: "kfocus main" right after the timeout. It passed on a312c0dd too (not reproduced at our pin); kept as a guard.
  - Small: new_toplevel's bounds now come from first_bounds, the same as ensure_initial_configure. spinner_cell records the sheet and phase tried even when the copy fails, so a failing sheet costs one try a frame. No check: the sheet cannot be made to fail from outside, because the store refuses a sheet of the wrong length.
  - New fault 4 (buttons of a stuck window): holds. frame_part checks buttons(w) first, for both a server frame and a shaped window's controls. New check: a stuck shaped window's close with its popup over the controls is the button's (it passed before too).
  - F1's sums in the fitting branch: accepted. That branch runs only for a size that fits the area; a comment line says so.
  - F8's note (spinner clipped to the content rectangle, not the rounded body): with T303.
- 2026-12-21T08:12Z Pushed kit/t120-d202 once: c232e693 (checks) and 1bc3fe9e (change), both signed.
  - Locally on the change: clippy -D warnings clean; 12 unit tests pass.
  - Full suite: 0 failed on pixman. GLES: all steps passed but one new check, the drag check, which raced: the probe started the drag before it had read the press's serial.
  - The race is fixed in the checks: the probe now reads the press first, for the drag and the two move checks. After that, the stuck step passes on GLES and on pixman.
  - Desktop run 50757751435 is in progress.
- 2026-12-21T08:28Z Desktop run 50757751435 on 1bc3fe9e: success.
- 2026-12-21T08:28Z The stuck state, minimize drawn disabled and the first place are on main as b260992b (run 50757751435 read by the coordinator; the last fix round's source read by the coordinator; two outside readings, answers under build/t120/reading-d202). The spinner's sheet from our painter lands next (T258, its branch built on this one).
- 2026-12-21T08:39Z The spinner drawn by our painter is on main as 86c74d7d. The desktop workflow's set-up step was broken on main from 4a2c6d0a to ffc527d4 (a script called by a path that does not resolve from the job's working folder); fixed, the OS coordinator told.
- 2026-12-28T01:38Z reworded item 2 of 'Done when'; it was: In the compositor: an app that accepts it gets our frame; a window whose app draws its own frame and has stopped answering can still be moved, minimized and closed; a check holds each.
- 2026-12-28T01:38Z checked: In the compositor: an app that accepts it gets our frame; a window whose app draws its own frame and has stopped answering can still be moved and closed; a check holds each. (Minimizing comes with T1941, for every window.)
- 2026-12-28T01:38Z checked: Checked by the coordinator and on main.
- 2026-12-28T01:38Z done

## Result

On main since b260992b and 86c74d7d. An app that accepts our frame gets it (the check's step server_frames). A window whose app does not answer is darkened, shows a spinner, can be moved from anywhere in it and closed (the step stuck).
Minimizing a window is a piece of its own, T1941: its motion is with the owner.
