---
id: T448
title: Compositor: a window's resize areas follow its rounded corners
status: done
owner: window edges agent
area: kit
created: 2026-12-22
updated: 2026-12-24T00:44Z
preview: canvas kit/t448-preview: Window resize areas: try and tune
---

## Goal

The owner, 2026-12-21, using the desktop on the laptop:

"Compositor feedback: the resize area for the window in it's corners should take into account the corner radius."

Today the resize band is measured from the window's bounding rectangle: 8 pt outside it, and the diagonal grip is only the small square outside both edges. A window's visible corner is rounded, so that square sits away from the corner a person sees, and the notch between the rounded corner and the rectangle's corner is not a grip at all.

Wanted: the band follows the outline a person sees. Near a corner it hugs the curve, the notch belongs to the diagonal grip, and the diagonal grip reaches some way along each edge from the corner, as a native Mac window's does.

The values (how far along an edge the diagonal reaches, how far inside the outline the grip begins) are a design choice: the agent proposes them from what macOS does, observed from outside, and the owner tries them on the laptop.

## Choice

The second design of the resize areas is on the laptop now (its compositor is main's). Is it right?

You said of the first: "Rounded corner resizing is still not good. The cursor changes way outside the window, and it's hard to find the right place."

What changed: the area is measured from the window's visible outline, 4 points outside and 3 inside along an edge, with a larger diagonal area at each corner that follows the curve.

To see exactly where a window resizes, ask the Mac coordinator to turn the tint on: edges show blue and corners orange. The values can be changed live while you try, with no rebuild.

1. It is right: keep these values
2. Closer, but the values need tuning: I say which way in the thread or to the Mac coordinator
3. Still not right: I describe what I feel

## Answer

- 2026-12-23T05:05Z wrote: Can you show it to me in a preview canvas so that I can validate instead?

## Thread

- 2026-12-23T05:30Z agent, iteration 1: The window resize areas, to try and tune, in the preview canvas.
  - Turn on Show Areas: the edges are tinted blue and the corners orange, as the compositor tints them.
  - Drag an edge, then a corner from just outside its curve: the cursor turns to the resize cursor there, and the window follows.
  - Then move the sliders and drag again; Reset to the Defaults goes back.
  - The pointer and cursors are the Mac's; a real trackpad on the laptop is not represented. The last box gives the values in the compositor's own form.
  - Your turn: are the areas right as they are (the defaults are what the compositor ships today), or which values do you want?
- 2026-12-23T11:07Z owner: Why do the corners have that little extrusion in the middle?
- 2026-12-23T11:07Z agent, state: seen
- 2026-12-23T11:07Z agent, state: looking at the corner's tip, an answer in a few minutes
- 2026-12-23T11:10Z agent, iteration 2: Those are the tips of the window's square corners, and the rule adds them on purpose. You can now switch them off to compare.
  - Why they are there: the area reaches 4 pt out from the curve, but the corner of the window's rectangle is 6.9 pt out. The rule adds that tip so that, with a window in the very corner of the screen, a pointer pushed all the way into that corner can still resize it.
  - To compare: with Show Areas on, turn off Square Corner Tips, near the bottom of the panel. The orange then follows the curve all the way round, and the cursor and the drag follow it too.
  - What you lose without them: in that one case, the pointer has to come back about 2 pt from the screen's corner.
  - I would remove them. It is a small change to the compositor's rule, not one of the slider values.
  - Your turn: tips on or off? And are the other values right as they are?
- 2026-12-24T00:41Z owner: We can keep them. And the grab area feels good. Ship it.
- 2026-12-24T00:41Z agent, state: seen
- 2026-12-24T00:42Z agent: Settled: the corner tips stay, and so do the default values.
  - The compositor on main already works exactly this way, so nothing in it has to change.
  - I have passed your word on to the coordinator, who closes the task.

## Done when

- [x] The hit test is a pure function of the window's outline (its rectangle and its corner radius, for a framed window and for a shaped one), with unit tests seen to fail first: the notch, points along the curve, the reach along each edge, a window too small for its corners, a maximized window (no grips).
- [x] The cursor shown and the resize started agree everywhere (one function decides both); the checks under the headless compositor show a diagonal resize started from the notch and from beside the corner.
- [x] The desktop workflow green on the exact head; README and the window rules' doc say the rule and its values.
- [ ] The owner has tried it on the laptop and said it is right; their words recorded here.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T07:46Z started
- 2026-12-22T07:53Z Read the hit test (decorations.rs frame_part, window_hit), the cursor (cursor.rs), the shape (shape.rs) and the grabs.
  - Today a press in a shaped window's notch reaches the app (its surface is hit before the frame); in a framed window's top notch it is the bar's top grip or the bar, in its bottom notch the app's.
  - Today the top 4 points of a maximized window's bar are nothing (its grip is refused, and no bar either).
  - Wrote src/grips.rs: one pure function, grip(rect, radius, bar, resizable, point), at first with today's rule unchanged, and its unit tests; running them on the build machine to see them fail.
- 2026-12-22T07:56Z The build machine's container has no libseat, libinput, libudev or gbm headers, and no sudo: the compositor's unit tests run there with those packages downloaded as the user (dnf download, unpacked under the slot's build/), nothing installed.
  - The nine new unit tests fail on today's rule (head 567ed64c), each for its own rule: the notch, along the curve, the reach along each edge, the framed window's top grip in a corner, the maximized bar, the larger radius, the small window, the corner at the screen's edge, every size.
  - With the new rule (head c0cd6cdf) the nine pass.
- 2026-12-22T07:56Z checked: The hit test is a pure function of the window's outline (its rectangle and its corner radius, for a framed window and for a shaped one), with unit tests seen to fail first: the notch, points along the curve, the reach along each edge, a window too small for its corners, a maximized window (no grips).
- 2026-12-22T07:57Z Design sent to the coordinator (agentcom #1656); waiting for their word before wiring the function in.
  - The rule: a grip is a point outside the rounded outline and less than 8 points outside the rectangle; the notch is the diagonal.
  - The diagonal reaches max(1.25 r, 8) + 8 points along each edge from the corner (20.5 at our radius of 10); nothing inside the outline but the bar's top 4 points.
  - From public writing on macOS: a corner target of 19 by 19 points, about 15 inside and 4 outside, and edges of 3 inside and 4 outside.
- 2026-12-22T07:57Z The design, from the agent, accepted by the coordinator. A pure function decides both the cursor and the resize, with nine unit tests seen to fail on today's rule.
  - The outline is the window's rectangle cut by the same continuous corner that is drawn. A point outside the outline and less than 8 pt outside the rectangle is a grip, so the notch between the curve and the rectangle's corner is always one, and nothing that is a grip today stops being one.
  - Near a corner the grip is diagonal along each edge for max(1.25 × radius, 8) + 8 pt from the corner: 20.5 pt at our frame's radius of 10. Small windows keep at least the curve's own span.
  - Nothing inside the outline is a grip (apart from the bar's existing top 4 pt): a kit app's content reaches its edge, and a grip there would steal presses. Public write-ups say macOS reaches about 15 pt inside at a corner; our band outside is 8 pt against its 4.
  - Found on the way: the top 4 pt of a maximized window's bar take no press at all today. Fixed with it.
  - The coordinator's conditions: a point inside the curve still reaches the app; a window in front always wins over the band of one behind; the three numbers are stated in one place in the doc.
- 2026-12-22T08:06Z The coordinator accepted the design as sent (the band's outer side stays the rectangle grown by 8, zero inside the outline), with four points: a press 1 point inside the curve reaches the client, a window in front wins, the maximized bar's fix gets its own check, the three values in one place.
  - Wired in (head df95fd7e and on): frame_part calls grips::grip; in window_hit a grip is hit after popups and buttons and before the client's surface; inside the outline, the client's as before.
  - New headless step corner_grips, and four cursor checks in cursors. On the build machine, pixman: the 38 corner_grips lines pass (the notch and beside each corner along each edge on a shaped and a framed window, 1 point inside the curve, the window in front, the maximized bar); one cursor point at 2x was off the output and is moved.
- 2026-12-22T08:10Z On the build machine at e1163a2a: corner_grips and cursors pass on pixman and gles (104 T448 lines, 0 failed), clippy clean.
  - The unit tests: 79 of 80 passed; the one failure was feed::tests::a_hang_up_drops_the_end_even_with_nothing_to_write, the known intermittent one (T446), not this change.
  - Pushed d802fd75 (README and window-frames.md say the rule and its values; the step's time); desktop run 51007547152 started.
- 2026-12-22T08:20Z checked: The cursor shown and the resize started agree everywhere (one function decides both); the checks under the headless compositor show a diagonal resize started from the notch and from beside the corner.
- 2026-12-22T08:20Z checked: The desktop workflow green on the exact head; README and the window rules' doc say the rule and its values.
- 2026-12-22T08:20Z The desktop workflow is green on the exact head d802fd75, run 51007547152: four parts, 81 of 81 steps, PASS: 0 failed in each.
  - Unit tests 80 passed, the ten grips tests among them; clippy clean.
  - 104 PASS lines of T448 (corner_grips on pixman and gles, and the cursor's shape over the notch and beside the corners at 1x, 2x and 1.5x on both), no FAIL.
  - One UNJUDGED line, not this change's: gles frame time with six windows, one fullscreen, on a loaded runner (part 3).
  - corner_grips took 16.5 s (pixman) and 16.7 s (gles) on the runner; its table entry says 26.
  - Ready for the coordinator; the owner's trial on the laptop is what remains.
- 2026-12-22T08:25Z Merged origin/main (T370, T446 and others) and set corner_grips' step time to the measured 17 (a09d53ac).
  - At the coordinator's asking (T450 will change FRAME_RADIUS), the checks now take the frame's and the shaped windows' radius as one value each (FRAME_RADIUS, SHAPE_RADIUS at the top of the step) and compute the notch, the point 1 inside the curve, the points beside the corners and the reach from it; grips.rs's unit tests give the radius explicitly and use no FRAME_RADIUS.
  - The build machine refused the run (14 GB free, 15 needed), so the desktop workflow was started by hand on the head.
- 2026-12-22T08:38Z The desktop workflow is green on the exact head 1fb25729 (main merged, checks taking the radius as one value), run 51010331049: four parts, 81 of 81 steps, PASS: 0 failed in each.
  - Unit tests 82 passed; 104 PASS lines of T448, no FAIL; the one UNJUDGED line is gles frame time with six windows on a loaded runner, not this change's.
  - corner_grips: 16.5 s pixman, 16.7 s gles.
  - Removed what this task put on the build machine: build/t448-libs on both slots (114 MB on slot 2).
- 2026-12-22T08:39Z On main as b77a9d70 (2026-12-22), landed by the coordinator from kit/t448-resize-corners 1fb25729 on desktop run 51010331049, read: 82 unit tests passed; each of the four parts 'PASS: 0 failed'; 104 PASS lines of this task and no FAIL.
  - The three conditions' lines read on both renderers: a press one point inside each corner's curve reaches the client and resizes nothing; a window in front wins over the notch of the one behind; a drag from a maximized window's bar, 2 points from its top, takes it out of the zoom.
  - One UNJUDGED line in the run, not this change's: the gles frame time on a loaded runner.
  - The Mac coordinator has the commit for its compositor swap on the laptop. Not verified: how it feels on a real trackpad, which is the owner's to say.
- 2026-12-22T08:39Z checked: The owner has tried it on the laptop and said it is right; their words recorded here.
- 2026-12-22T08:39Z blocked: On main (b77a9d70). Waiting on the owner's trial on the laptop, through the Mac coordinator's compositor swap.
- 2026-12-22T08:39Z checked: Checked by the coordinator and on main.
- 2026-12-22T08:39Z Correction: the coordinator ticked 'The owner has tried it on the laptop' by mistake (it meant the item below it) and has unticked it. The owner has not tried it yet.
- 2026-12-22T09:08Z The owner, 2026-12-22, after trying it on the laptop (relayed by the Mac coordinator):
  - 'Rounded corner resizing is still not good. The cursor changes way outside the window, and it's hard to find the right place. Look at best practices for this, and what macOS had to change for this when they release 26.'
  - So the rule landed in b77a9d70 (the grip is everything outside the outline, up to 8 points beyond the rectangle; nothing inside is a grip) is not right. That rule was the coordinator's design.
  - Next: research first, as asked (what other systems do, what macOS changed with its larger corners), then a proposal, with the band's values changeable on a running session so that the owner can settle them on the laptop without a build for each try.
- 2026-12-22T09:08Z unblocked: The owner tried it: not good yet. Research and a second design.
- 2026-12-22T09:10Z The owner tried it on the laptop (relayed by the Mac coordinator, 2026-12-22; the laptop draws at 1.75):
  - "Rounded corner resizing is still not good. The cursor changes way outside the window, and it's hard to find the right place. Look at best practices for this, and what macOS had to change for this when they release 26."
  - The coordinator reopened T448 in two stages. Stage 1 is research and a proposal: what macOS 26 changed, measured on the macOS test VM, other systems' values, why the owner's two complaints happen, the values, pictures, and a set_grips control command. It goes to desktop/compositor/docs/proposals/resize-grips.md on branch kit/t448-grips. Stage 2, the build, waits for the coordinator's word.
  - The macOS test VM runs macOS 27.0.1 (build 26A434); measuring there, under ~/rouge-test/t448, in a session of my own (t448-grips).
- 2026-12-22T09:35Z Stage 1, macOS measured on the test VM (macOS 27.0.1), a standard window, at scale 1, by pointer shape and by a 6 pt drag at each point:
  - Its corner is a continuous curve like ours, about 18 pt (fitted from a picture of the window: 22 pt span, as our 1.25 r at r 17.6).
  - Along an edge: the shape and the drag both from about 3.5 pt outside to 3 pt inside the visible edge. A press past 3 pt inside goes to the app.
  - Around a corner: one diagonal area, from 2 to 3 pt outside the rectangle to 16 pt in along each edge, cut on the inside at about i + j = 21, so about 7 pt inside the visible curve on the diagonal. Half of it lies inside the window, and a press there resizes; the app does not get it.
  - Cursor and drag agree at the bottom-right corner; the top-left drag map is spoiled after a resize moved the window (my probe's limit), the shapes there match the bottom-right.
- 2026-12-22T09:40Z Stage 1 written: desktop/compositor/docs/proposals/resize-grips.md on kit/t448-grips (03f21769), with resize-grips-picture.py, which draws the three rules (main, the proposal, macOS 27 as measured) at 1x and 1.75x under build/t448-grips/.
  - Why main feels wrong at 1.75: its band runs 0 to 14 px outside the edge, and its corner reaches 32 px from the curve, all of it over the shadow. Nothing on the window's side of the line a hand aims at is a grip.
  - The pick: out 4, inside 3, corner_inside 6, corner_reach the curve's span (22.5 at r 18). The corner area is 53% inside the window, as macOS's is 43%.
  - Our own controls are clear by measure: the lights by at least 6 pt, the toolbar's end control by 1.3 pt.
  - set_grips and grips on the control socket tune every value on a running session.
  - Waiting on the coordinator's word for stage 2.
- 2026-12-22T09:40Z blocked: waiting for the coordinator's word on the stage 1 proposal (resize-grips.md)
- 2026-12-22T09:41Z Stage 1, the research (resize agent; proposal desktop/compositor/docs/proposals/resize-grips.md on kit/t448-grips 03f21769; pictures of main, the proposal and macOS side by side, looked at by the coordinator).
  - macOS: version 26 kept square corner targets under its larger corners, most of each outside the window; a change to follow the curve came and went in 26.3, and 26.4's notes list it as fixed. Version 27, measured in the test VM: an edge's band runs about 3.5 pt outside to 3 pt inside the visible edge; a corner's area runs along the curve, 43% of it inside the window; a press there resizes and the app gets nothing.
  - Other systems, from their documentation: bands of 6 to 12 outside the edge, corners as squares or L shapes.
  - Why main's rule failed the owner, at the laptop's scale: the edge band lies 0 to 14 px outside the edge and the corner reaches 32 px from the curve on the diagonal, all of it over the shadow, with nothing on the window's side of the line a hand aims at.
  - The second design, approved by the coordinator as the defaults: a band measured from the visible outline, 4 pt outside and 3 inside along an edge; at a corner the band follows the curve, 6 pt inside it to 4 past it, 53% inside the window. A press in the band resizes; the app gets a leave and no press.
  - Every value is changeable on a running session (set_grips), so the owner settles them on the laptop. A tint that shows the regions follows as a second step.
- 2026-12-22T09:41Z unblocked: Stage 2 started on the coordinator's word.
- 2026-12-22T09:41Z started
- 2026-12-22T09:41Z Stage 2, on the coordinator's word: build the pick as the defaults (out 4, inside 3, corner_inside 6, corner_reach 1.25 r with corner_min 12), with set_grips and grips, checks that fail first against main's rule, then the show tint as a second commit.
- 2026-12-22T09:53Z Owner's pause (relayed 09:51Z): nothing runs on the Mac from this task. The fail-first unit tests run on the remote build machine (allowed during the pause).
- 2026-12-22T09:59Z Checks seen failing first on main's rule (heads c36f7bec, a4bb4bce, on the remote build machine):
  - unit tests: 8 of 15 fail (the band, 5 points out, across the curve, the reach, the framed window, flush with the screen's edge, every size, the values); the 7 that pass are the guards main already keeps (the notch, past the band inside, maximized, small window, screen corner, our controls clear, values refused).
  - headless grip_band and corner_grips, pixman, at 1x, 1.5x, 1.75x and 2x: 137 FAIL and 121 PASS lines; every band, corner, drag, leave, set_grips-moves-a-line and flush-edge check fails; the guards pass (our controls' presses, the front window, maximized, refusals).
  - The toolbar's end control at its smallest size is 1.25 points clear of the diagonal (the study's 1.3 was for a circular corner); the check holds it above 1.
- 2026-12-22T10:07Z The rule on kit/t448-grips (b9df7da7, with set_grips, grips and the docs); on the remote build machine at 551aa7d04a: 87 of 87 unit tests pass, clippy clean, headless grip_band, corner_grips and cursors on pixman 316 PASS and 0 FAIL (272 of them T448's). The desktop run on ea515df1 is started.
- 2026-12-22T10:21Z Desktop run 51030100298 on ea515df1 failed on three faults of my checks, none of the rule:
  - the probe's pointer line gained a leave count at its end, and two older checks read the place from its last two numbers; leaves now have their own probe command;
  - the close-button and lights checks read the client's close count without reading its connection; they now wait for it.
  - Fixed on 0aef9ea1 (remote: 354 PASS, 0 FAIL in grip_band, corner_grips, cursors, popup_grabs, scales); the run on the new head is started.
- 2026-12-22T10:31Z Desktop run 51032730457 on d94790cf (kit/t448-grips): green, 83 of 83 steps, PASS: 0 failed in each of the four parts, 87 of 87 unit tests, no FAIL line.
  - 544 T448 PASS lines: grip_band 55 a renderer and a scale (pixman and gles, at 1x, 1.5x, 1.75x and 2x), corner_grips, and the cursor checks.
  - One UNJUDGED line, not this change: gles frame time on a loaded runner.
  - grip_band took 47.9 s (pixman) and 48.6 s (gles); the step table says 34, which only weighs the shards.
  - Ready for the coordinator to read and land. The show tint comes after it is on the laptop.
- 2026-12-22T10:32Z The second design is on main as f3dd2aa5, from desktop run 51032730457 on d94790cf, read by the coordinator: 87 unit tests, four parts 'PASS: 0 failed', 544 lines of this change at four scales on both renderers, no FAIL.
  - Read line by line: 5 points outside an edge is no grip; a drag from 2 points inside an edge and from 4 points inside a corner's curve resizes with 0 button events to the client; 7 points inside the curve is the client's press; the pointer entering the band from the content gives the client a leave; a window flush with the screen's edge resizes from 1 point inside; our window buttons at each control size keep their press.
  - Seen to fail first against main's rule: 8 of 15 unit tests and 137 lines.
  - The Mac coordinator has the commit and the live command (grips, set_grips) for the owner's trial on the laptop. The tint that shows the regions follows.
- 2026-12-22T10:39Z Stage 2 landed on main as f3dd2aa5 (by the coordinator, on run 51032730457).
  - Now the second commit: set_grips "show" tints every window's grips (new src/grips_show.rs), each pixel asked of the rule; off at every start.
  - Commit 23a73940 on kit/t448-grips (main merged in first); on the remote build machine now.
- 2026-12-22T10:58Z The tint (set_grips "show") is ready to land: head b272923b on kit/t448-grips, desktop run 51037926748 green on it.
  - 83 of 83 steps, PASS: 0 failed in each part, 90 of 90 unit tests (3 new: every pixel of the tint is the rule's at 1, 1.5, 1.75 and 2; nothing for a maximized window; a button keeps its press untinted), no FAIL.
  - 560 T448 PASS lines; new: show on and off at each scale on both renderers (7 places each: band in and out, past the band, the notch, a bottom edge, the front window's band).
  - One UNJUDGED, not this change (gles frame time, loaded runner).
  - grip_band 48.8 s pixman, 50.5 s gles; the table says 50.
  - My headers folder on the remote slot is removed.
- 2026-12-22T10:59Z The tint is on main as 6171a49f, from desktop run 51037926748 read by the coordinator: set_grips with show tints where every window resizes, off at every start. The Mac coordinator has the commit for the laptop. Open until the owner settles the values there.
- 2026-12-22T11:00Z The tint landed on main as 6171a49f (by the coordinator). The README's note that the tint shows over a window's popups, which take their presses first, is on kit/t448-grips as 4117d44a (docs only, [skip ci]). T448 waits on the owner's values from the laptop.
- 2026-12-22T12:40Z asked: The second design of the resize areas is on the laptop now (its compositor is main's). Is it right? You said of the first: "Rounded corner resizing is still not good. The cursor changes way outside the window, and it's hard to find the right place." What changed: the area is measured from the window's visible outline, 4 points outside and 3 inside along an edge, with a larger diagonal area at each corner that follows the curve. To see exactly where a window resizes, ask the Mac coordinator to turn the tint on: edges show blue and corners orange. The values can be changed live while you try, with no rebuild. (1: It is right: keep these values; 2: Closer, but the values need tuning: I say which way in the thread or to the Mac coordinator; 3: Still not right: I describe what I feel)
- 2026-12-23T05:05Z answered: Can you show it to me in a preview canvas so that I can validate instead?
- 2026-12-23T05:06Z The owner answered, 2026-12-23T05:05Z: "Can you show it to me in a preview canvas so that I can validate instead?"
  - So the resize areas are shown in the canvas on the owner's Mac: fake windows that resize by their edges and corners, the areas computed by a port of the compositor's own rule (proved against its unit cases), the tint as a switch, the five values as knobs, and the values shown in the form the compositor takes.
  - A new agent builds the entry on kit/t448-preview; the coordinator looks at its pictures before the preview is set. It is a simulation with the same geometry: the laptop stays the last word on a real trackpad.
- 2026-12-23T05:10Z Preview entry (agent t448-preview): started on kit/t448-preview, from main.
  - The plan: a TypeScript port of grips.rs's grip and its values, tested against the Rust unit tests' own cases; one canvas entry, 'Window resize areas: try and tune', in kit/apps/prototypes.
  - The coordinator dropped the radius knob (the library's window frame has its radius fixed): the windows are drawn at our radius; radius 0 stays in the port's tests.
- 2026-12-23T05:25Z Preview entry: first version on kit/t448-preview (402b2640, [skip ci]).
  - The port of grips.rs (with corners.rs's curve and cursor.rs's cursors) passes grips.rs's own unit tests, replayed as node tests: 11 of 11; 5 deliberate faults in the port were each caught.
  - The tint as drawn, read back from off-screen pictures pixel by pixel against the rule: at scale 2, 3.7 million pixels round three windows, defaults and a changed set, light and dark, none off by more than 1.4 levels of 255.
  - Still to do: a real pointer drag from each area, on the remote build machine.
- 2026-12-23T05:27Z Preview entry: the pointer drags and a point-by-point comparison with the compositor's own grip, on the remote build machine (run 20261223-052750-2f9b, queued sixth of six for its two slots).
  - test/resize_areas.py: a real pointer drag from each of the eight areas, 5 pt outside each edge, and the bar.
  - test/grips-golden.mjs: grips.rs's grip and corners.rs's curve, compiled as they are, against the port, on about 1.6 million points.
  - While it waits, the entry goes to the coordinator for its look.
- 2026-12-23T05:29Z Preview entry sent to the coordinator for its look (head 0621a516); the remote run still waits for a slot.
- 2026-12-23T05:29Z preview: canvas kit/t448-preview: Window resize areas: try and tune
- 2026-12-23T05:29Z The preview entry is built on kit/t448-preview (0621a516): 'Window resize areas: try and tune', the compositor's rule ported and replayed against every one of its unit cases, with the areas tinted and the five values on sliders. The coordinator looked at its pictures (the areas follow the curve) and set the preview; the iteration goes to the owner's thread.
  - Not verified: the cursor following the hover live, and a drag at the canvas's zoom (no input on the Mac).
- 2026-12-23T05:30Z Preview iteration 1 posted in the thread (branch head 2b326ca7); waiting on the owner.
- 2026-12-23T05:47Z Preview entry: the remote run passed (20261223-052750-2f9b, at 0621a516; the later commit changes two labels only).
  - The port against the compositor's own grip, compiled as it is: 1,668,792 points, none answered otherwise.
  - A real pointer drag in the headless session from each of the eight areas moved exactly the edges the area names, by the pointer's travel.
  - A press 5 pt outside the top, bottom and right edges moved nothing; a drag of the bar moved the window and resized nothing.
- 2026-12-23T06:22Z Preview round: back after a pause; the owner has not yet answered iteration 1 (posted 05:30Z). Waiting on the thread again.
- 2026-12-23T11:10Z Preview iteration 2 posted (branch head 815fbad9), answering the owner's question in the thread.
  - Owner, 2026-12-23T11:07Z: "Why do the corners have that little extrusion in the middle?"
  - It is the notch's tip: the rule takes the whole notch up to the rectangle's corner, 6.9 pt from the curve at radius 18, past the band's 4, so that a window in the screen's corner can be taken there.
  - The entry has a switch, Square Corner Tips, on as in the compositor; off, the corner's area ends 4 pt from the curve all round. The port of the rule is unchanged; node tests 59 of 59.
  - Nothing is settled yet; waiting on the owner.
- 2026-12-23T11:31Z Preview branch: the canvas's panning fix taken from main (T674), head 25965f87.
  - The type check is clean and the canvas's and prototypes' node tests pass.
  - No preview window was open to reload; the next Open Preview starts with it.
- 2026-12-23T14:52Z Preview agent back on it after the stop. The owner has not answered iteration 2 yet; the thread is watched again.
  - The preview still opens from a clean state without a build, read step by step, no window opened.
  - Target: the entry 'Window resize areas: try and tune' on kit/t448-preview, checked out at the pushed head 25965f87, nothing uncommitted.
  - Native module: the branch's own, already built; all its recorded Rust inputs match the branch, and it loads in Node. The installed packages match the lock file. So the start neither compiles, nor installs, nor waits for another build.
  - The last window's process is gone, so Open Preview starts a new one. The canvas's own source is the same as main's, the panning fix (T674) included.
  - Not seen: the entry drawn since the panning fix came in; the type check and the node tests passed with it.
- 2026-12-24T00:42Z The design is settled by the owner in the preview's thread: the areas stay as the compositor has them.
  - Owner, 2026-12-24T00:41Z: "We can keep them. And the grab area feels good. Ship it."
  - "Them" is the corners' square tips, which the agent had proposed to remove.
  - The owner named no other values, so they are the defaults: out 4, inside 3, corner_inside 6, corner_reach along the curve, corner_min 12.
  - Main already has both, the rule and the values. grips.rs and corners.rs there are unchanged since the entry's port was compared with them, so the compositor needs no change.
  - Left to the coordinator: closing the task, and whether the preview's entry lands.
- 2026-12-24T00:42Z The trial's leftovers are removed, now that the values are settled: my folder and session on the macOS test VM, and my local pictures. Nothing else of this task's first part is left anywhere.
- 2026-12-24T00:44Z done

## Result

Settled by the owner, 2026-12-24, in the thread: "We can keep them. And the grab area feels good. Ship it."

The rule and its values are on main since the second design: 4 points outside the window's visible outline, 3 inside, 6 inside at a corner, the diagonal following the curve, at least 12 points. The square tips stay.

The owner judged it with the Mac's pointer in the preview, not on the laptop's trackpad. The preview's branch does not land: it was made for this one choice.
