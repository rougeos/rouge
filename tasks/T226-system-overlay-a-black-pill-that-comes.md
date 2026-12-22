---
id: T226
title: System overlay: a black pill that comes out of the black bar like a liquid
status: done
owner: liquid overlay agent
area: kit
created: 2026-12-19
updated: 2026-12-22T00:15Z
parent: T194
---

## Goal

The owner, 2026-12-18, after seeing the desktop with the black menu bar (T133) and the overlay candidates (T194):

"Continuing with these theme of having the menu bar be black and 'outside' the main area:

could we try the sound overlay be a rounded pill that is centered on screen

and 'comes out' of the black area with a sort of fluid animation (a little like what Apple does with liquid glass, but black instead) where it looks like the two shapes start merged, but then separate in a way that reminds of a liquid."

A motion asked for by the owner, so it is a named exception to "no entrance animation by default";

the reason is the owner's request and the idea that the bar and what comes out of it are one black material outside the desktop.

## Choice

The liquid pill is in your canvas: Prototypes / Desktop, 'Desktop: overlay from the black bar (compare)'.
Press Volume Up/Down, Mute or the brightness buttons: the pill swells out of the black bar, necks, pinches off and settles 8 pt under it, and goes back into the bar after 1.5 s.
Sliders change the duration (0.72 s out), the stretch, the neck's width, the pill's size and its distance from the bar; 'Hold' freezes the motion at any moment.
A second entry shows the motion in stills.
What to tell me, in a note or by picking:
(1) the motion: as drawn, without the stretch and spring-back, or shorter (0.45 s) for something seen many times a day;
(2) where it rests: 8 pt under the bar, further down (16 to 20 pt), or never quite separating;
(3) the way back: into the bar as drawn, or a plain fade;
(4) its size: 232 by 44 as the earlier overlays, or smaller (200 by 36);
(5) whether other things should leave the bar the same way (notification banners, the bar's menus).

1. Good as built: keep it as the overlay for the black-bar desktop
2. Right direction: I'll give changes in a note
3. Not this: keep the earlier overlay candidates

## Answer

- 2026-12-21T03:54Z option 2: Right direction: I'll give changes in a note; Not sure yet if I like it or not. But a few things to change for now: Animation needs to be faster, with less bounce, and a smooth end. We also need the content to move with the pill (it can start appearing earlier). Also: the pill shape should use curvature continuity.

## Done when

- [ ] How the liquid look is drawn, decided on evidence and logged before the large part: the two shapes (the black bar's edge and the pill) as one surface that separates, drawn by the GPU at the display's rate with no per-frame work in the interface;
  - a fallback without a GPU and with reduced motion
- [ ] A live entry in the canvas under Prototypes / Desktop, on the desktop with the black menu bar: a volume change brings a black rounded pill, centered across the screen, out of the bar;
  - it starts merged with the bar and separates like a liquid; it goes back the same way;
  - knobs for the timing and the amount of stretch
- [ ] Stills of the motion at fixed moments and the motion's numbers (duration, frame cost on a GPU); the overlay's content (icon and level) legible throughout;
  - a behaviour check for what it announces and that it never takes the focus; the candidates already shown unchanged
- [ ] Looked at by the coordinator on main and put to the owner

## Log

- 2026-12-19T00:19Z started
- 2026-12-19T00:22Z Stage 1, read at the renderer's pin and on kit/t223 at fff3d0e9, nothing built yet. Chosen: (a), a signed-distance shader drawn as a second built-in scene, 'liquid', beside the dust.
  - Evidence: (b) the renderer has no element for an arbitrary filled outline that changes each frame (icons are fixed glyph paths), so an outline per frame would need the interface to rebuild every frame, which is the per-frame work we rule out;
  - (c) the renderer blurs only what is behind an element (backdrop blur);
  - there is no blur of a layer's own shapes nor an alpha threshold, so the gooey trick would need a renderer patch and two extra full passes, and its edge is only as good as the blur's precision. (a) needs no renderer change:
  - the scene element kind of T223 already hands our code the device and a place in paint order.
  - The shape: the bar's lower edge (a half plane at the bar's height) united with a rounded rectangle (the pill) and a small bulge of the bar, by a polynomial smooth minimum whose radius makes the neck;
  - the pill's place, its stretch and the smoothing radius are closed-form functions of the time since the change (springs written as damped cosines, no state), so any moment can be drawn alone (stills, a 'hold at' slider) and the interface does no work per frame.
  - Antialiased from the distance in device pixels.
  - Only the part below the bar is drawn (the bar's own pixels, its items included, are never covered), in the bar's black (#000), so the two read as one material.
  - What the scene interface lacks, added in the smallest way inside backend-rune:
  - a per-element start (the clock when the element first draws, and again when its 'shown' number flips, so the way back has its own start),
  - drawing with transparency in one pass (the dust draws an opaque float target; the liquid needs neither the target nor opacity), and a still on a software adapter that is the pill at rest.
  - The content (icon and level, our ordinary elements in white) is not inside the shape: it appears at the pill's resting place when the neck breaks, with a short fade, and fades out before the pill goes back up, so it never swims in a stretching blob.
  - Reduced motion and no GPU: an ordinary black pill element in place, no scene.
- 2026-12-19T00:35Z Built the first version on kit/t226, from kit/t223 at fff3d0e9:
  - the liquid scene (crates/core/src/liquid.rs: its motion as closed forms of the time, with unit tests, in the core so that CI runs them; crates/backend-rune/src/scene/liquid.rs and liquid.wgsl: drawn in one pass with transparency, registered in scene.rs beside the dust without changing it),
  - the prototype (desktop/liquidOverlay.tsx, liquid-motion.ts, liquidOverlay.canvas.tsx: a live entry with knobs and a hold slider, and an entry of stills), a behaviour check (test/app/liquidOverlay.tsx, liquid_checks) and the scene's section in docs/scenes.md.
  - First remote build and pictures running.
- 2026-12-19T00:48Z The look reworked on pictures (stills at 2x drawn through the GPU path by the build machine's software Vulkan): a first version joined bar and pill by a smoothing wide at the middle, which made a wide flat bridge with long sharp slits beside it;
  - now the neck is its own shape, a vertical stroke from inside the bar to the pill's top whose thickness is a half sine between its ends and its middle,
  - flared into each side by a smooth minimum (16 pt) while the bar and the pill meet each other only through a 6 pt fillet, so that once it lets go they cannot join again.
  - Its middle thins as (time left)^(2/3) while its ends keep a third of the pill's height, so at the break it is an hourglass pinched at the middle; the two cones left are drawn back within 0.1 s;
  - the pill, carried 14 pt past its place, springs back 3 pt beyond and settles; the bar's edge rings once.
  - Stills read: no kink at the neck or the fillets at any of the 14 moments, the bar's pixels never covered, content only after the break.
  - Remote: build, type check, the 6 motion tests in kit-core, both entries snapshot,
  - and the new behaviour check (8 checks: status named 'Volume, 63%' polite, focus stays on the button, nothing focusable, rests at 384,36 232x44 in a 1000 pt window, updates in place, Tab skips it, gone after its time) pass.
- 2026-12-19T00:50Z Pushed for a workflow run on kit/t226 (run 50420887287, started by hand since the last push held docs only; arm64 and the macOS compile).
  - The design note: notifications.md section 11 (what it is, how it is drawn, the content, what stays from T194, five questions for the owner with options);
  - the motion rule in design/README.md names this as an exception the owner asked for.
  - Not done: frame times on a real GPU; the macOS test VM's session is not named in kit/docs and the rex sessions on this machine are not known to be it, so none was touched.
- 2026-12-19T01:31Z Merged origin/main (T223 scenes e7b0d3e8, pin ecae9f02, T225) into kit/t226 at 659e9bc0:
  - conflicts in behaviour.py (both kept), scene.rs (main's, with the liquid changes reapplied), dust.wgsl and scenes.md's dust lines (main's), notifications.md (T225's section 11 kept; the liquid overlay is now section 12, the README's line updated).
  - Cause of the failed first-frame check in run 50420887287: on a software adapter the window paints on the CPU and moves to the GPU only on the first frame that holds a scene;
  - that frame is painted by the CPU without the scene (the renderer's degraded paint for an effect slot), so the stills entry showed its first frame with no liquid.
  - Change: the overlay keeps its scene mounted (hidden, drawing nothing) while gone, so the move to the GPU happens before the first change, not on it.
  - Remote first-frame check over the desktop, notification and lock screen entries: 11 pass, 1 fails, the live entry, by 5 pixels off by 1 level (the CPU painter's frame against the GPU's, on that first move).
  - Behaviour checks: 8 of 8 pass. Workflow run 50425625709 started on 0c0e6653.
- 2026-12-19T02:01Z Run 50425625709 on 0c0e6653 (merged head): build, macOS, behaviour 1 and 2, unit and pictures pass;
  - conformance fails one entry of 176: first-frame on the live overlay entry, 238 pixels off by 1 level in its first frame.
  - That entry is the run's first with a scene: the window, on the runner's software adapter, moves from the CPU painter to the GPU on it, and the two painters differ by one level.
  - The stills entry now passes. Not fixable inside kit without loosening the check or relying on order;
  - the fix belongs in the renderer (a frame that first needs the GPU for an effect slot keeps the previous picture until the GPU draws it, as a first frame does) or in the check (judge from the move to the GPU on).
  - For the coordinator to decide. Waiting on that decision.
- 2026-12-19T02:03Z Coordinator's decision on the failed first-frame check: neither loosening the check nor a renderer patch.
  - Rule, recorded in spec 13: where there is no GPU, or only a software one, a scene never changes how the window is drawn;
  - the window stays on its painter and the scene shows a plain form drawn by ordinary means (the liquid: nothing, the pill appears in place).
  - The agent makes that change in the backend on kit/t226, checks whether keeping the scene mounted is still needed on a real GPU, takes stills on the macOS test VM's GPU for the coordinator to read, and compares the entries already shown one by one.
  - The gold scene's agent (T232) is told.
- 2026-12-19T02:10Z Coordinator's rule (no real GPU: a scene never changes how the window is drawn) implemented at 34be122f's parent:
  - scene.rs learns once, from the adapter of the first frame drawn on a GPU, whether scenes are drawn (until then, and on a software adapter, the element is its plain form: dust a flat fill, liquid its pill at rest while shown), and re-runs the view when a real GPU is found;
  - view.rs mixes that into the memo keys; docs/scenes.md has 'Without a GPU';
  - the open note is in patches/rune/README.md. The liquid scene is no longer kept mounted while gone.
  - Merged main again (34be122f).
  - Remote: first-frame, behaviour and a picture comparison of the desktop prototypes against main started; macOS VM build for GPU stills started in its own session under rouge-test/t226.
- 2026-12-19T02:26Z Run 50429481993 on 34be122f (the no-GPU rule, scene no longer kept mounted): every job green, macOS included; first-frame passed in conformance.
  - Remote picture comparison, desktop prototypes, this branch against main (CPU painter, light and dark):
  - all 19 entries both had, 38 pictures, identical, among them the T194 system change overlay entries, T133's menu bar and dock, T203's notifications and centers, and every T225 notifications-on-black entry;
  - the two liquid entries exist only here. macOS VM (Metal), stills at scale 2 drawn on the GPU: the neck forms, pinches and breaks at 45%, the return joins and is drawn in.
  - Merged origin/main again (30d42aaf, T094 and T212, no conflicts, no markers) and pushed for the run on the merged head.
- 2026-12-19T02:35Z Main is red on one check since the dust landed (T223, e7b0d3e8): run 50427733261 on ea882f13 fails first-frame.entries on 'Lock screen: A, B and C over each background (compare)' in conformance on arm64 and x86_64, 173 of 174 passing, nothing else failing.
  - T223's own branch run had passed it (the entry that first holds a scene gets one frame from the CPU painter, and which entry that is depends on what else is in the canvas).
  - This branch's rule is the fix; it must show that check passing on its merged head (run 50431615696).
- 2026-12-19T02:45Z Run 50431615696 on the merged head 30d42aaf (main with T094 and T212): every job green, macOS included.
  - Conformance: first-frame.entries passed 177, failed 0, only 'Lock screen (compare)' skipped as moving, so the lock screen's grid 'A, B and C over each background' (failing on main since the dust landed) was judged and passes.
  - GPU stills from the macOS VM, scale 2, light and dark: build/t226/stills/ in the main checkout (gitignored).
  - Left on the VM: rouge-test/t226, 2.8 GB (a clone and its build, the snapshots), its session closed. Finished; for the coordinator to review.
- 2026-12-19T02:51Z Landed on main as 71fe8485 (branch run 50431615696 read: every job green with macOS, first-frame judging 177 entries with none failing, the lock screen's backgrounds grid among them; the agent's one-by-one comparison of the 19 desktop entries already shown, 38 pictures, identical).
  - The coordinator read the stills taken on the macOS test VM's GPU (the bulge at 15%, the neck at 30%, the pinch at 45%, the content from 60%; the way back joining the bar) and removed the renderer's name from one comment in the core before landing.
  - Merged tree type-checked, structure and style tests 10/10.
  - Mac module rebuilt (136 s), the owner's canvas and Tasks app reopened (healthy, 229 entries; recording rec-63); 452 of 454 pictures equal the set from before (the motion loops only).
  - The live entry and the stills entry read on the Mac.
  - One difference from the coordinator's wording, accepted: without a GPU the liquid's plain form is the pill at rest (not nothing), because an app cannot know whether scenes are drawn.
  - The five questions of the design note go to the owner's inbox.
- 2026-12-19T02:51Z asked: The liquid pill is in your canvas: Prototypes / Desktop, 'Desktop: overlay from the black bar (compare)'.
  - Press Volume Up/Down, Mute or the brightness buttons: the pill swells out of the black bar, necks, pinches off and settles 8 pt under it, and goes back into the bar after 1.5 s.
  - Sliders change the duration (0.72 s out), the stretch, the neck's width, the pill's size and its distance from the bar; 'Hold' freezes the motion at any moment.
  - A second entry shows the motion in stills.
  - What to tell me, in a note or by picking: (1) the motion: as drawn, without the stretch and spring-back, or shorter (0.45 s) for something seen many times a day;
  - (2) where it rests: 8 pt under the bar, further down (16 to 20 pt), or never quite separating;
  - (3) the way back: into the bar as drawn, or a plain fade;
  - (4) its size: 232 by 44 as the earlier overlays, or smaller (200 by 36);
  - (5) whether other things should leave the bar the same way (notification banners, the bar's menus).
  - (1: Good as built: keep it as the overlay for the black-bar desktop; 2: Right direction: I'll give changes in a note; 3: Not this: keep the earlier overlay candidates)
- 2026-12-21T02:07Z reworded: The liquid pill is in your canvas: Prototypes / Desktop, 'Desktop: overlay from the black bar (compare)'.
  - Press Volume Up/Down, Mute or the brightness buttons: the pill swells out of the black bar, necks, pinches off and settles 8 pt under it, and goes back into the bar after 1.5 s.
  - Sliders change the duration (0.72 s out), the stretch, the neck's width, the pill's size and its distance from the bar; 'Hold' freezes the motion at any moment.
  - A second entry shows the motion in stills.
  - What to tell me, in a note or by picking: (1) the motion: as drawn, without the stretch and spring-back, or shorter (0.45 s) for something seen many times a day;
  - (2) where it rests: 8 pt under the bar, further down (16 to 20 pt), or never quite separating;
  - (3) the way back: into the bar as drawn, or a plain fade;
  - (4) its size: 232 by 44 as the earlier overlays, or smaller (200 by 36);
  - (5) whether other things should leave the bar the same way (notification banners, the bar's menus).
  - (1: Good as built: keep it as the overlay for the black-bar desktop; 2: Right direction: I'll give changes in a note; 3: Not this: keep the earlier overlay candidates)
- 2026-12-21T03:54Z answered: option 2 (Right direction: I'll give changes in a note); Not sure yet if I like it or not.
  - But a few things to change for now: Animation needs to be faster, with less bounce, and a smooth end. We also need the content to move with the pill (it can start appearing earlier).
  - Also: the pill shape should use curvature continuity.
- 2026-12-21T03:55Z Owner, 2026-12-21: right direction, changes in a note: 'Animation needs to be faster, with less bounce, and a smooth end.
  - We also need the content to move with the pill (it can start appearing earlier). Also: the pill shape should use curvature continuity.'
  - An agent makes these the entry's defaults on kit/t226-pill, changing nothing else.
- 2026-12-21T03:55Z started
- 2026-12-21T04:02Z Agent on the owner's 2026-12-21 changes (branch kit/t226-pill). Read: the motion is our closed form (kit_core::liquid) drawn by the scene; the content is ordinary elements placed at rest.
  - Gap found: the framework has no way to move an ordinary element on a curve of ours in step with a scene without the interface doing work per frame (a transition with a curve that settles inside 0..1 becomes the renderer's spring, enter/exit effects are fixed kinds, a bind follows values that only drags and scrolls publish).
  - Proposed to the coordinator before building it: the liquid scene publishes its pill's offset as a shared value each frame and the pill (an ordinary black element, continuous corners, clipping its content) follows it with an ordinary bind;
  - the scene takes the pill's drawn place from the frame (its shape, as the gold's clock) and draws only the neck and the bar's edge around it.
- 2026-12-21T04:06Z Coordinator approved the three framework points (shapeOf on the liquid, a shared value the scene publishes and an ordinary bind, the bound-offset fix in view.rs), with conditions:
  - a check for the view.rs fix alone, the gold's pictures and checks unchanged, the plain form checked to be the pill at rest with nothing else drawn, and the shared value and shapeOf written in docs/protocol.md.
  - Building it.
- 2026-12-21T04:15Z Built on kit/t226-pill (f8cce11f, [skip ci]):
  - core motion rewritten (quartic ease-out 0.4 s, no stretch, neck breaking at 60%, ease-in-out 0.32 s back, no ringing),
  - the pill an ordinary black element with continuous corners holding the content and moved by the scene through a shared value and a bind,
  - the scene drawing only the neck and bar's edge around the pill's drawn place with superellipse ends (n = 2^1.1),
  - the bound-offset fix in view.rs,
  - docs (scenes.md, protocol.md, notifications.md section 12),
  - the canvas entry (Content at knob, notes, magnified end comparison),
  - behaviour checks (content follows, plain form is the pill alone, bind starts at its source).
  - Remote: core tests and backend lint running; Mac snapshots building.
- 2026-12-21T04:16Z Found:
  - snapshot-mac from a worktree shares build/kit-mac/target with the main checkout,
  - and Cargo judges a workspace crate's freshness by file times with the same artifact names in every worktree,
  - so my first build linked main's kit-core (failed on main's newer code) and a worktree's build can be linked into main's module the other way.
  - Told the coordinator; building my pictures with a target folder of my own (full renderer build on the Mac, under nice).
- 2026-12-21T04:19Z Remote (ceb9e401): kit-core liquid tests 10/10, among them the smooth end read frame by frame.
  - Way out at 0.4 s, the pill's steps over the last 40% (from the break) at 60 Hz:
  - 0.73, 0.52, 0.36, 0.23, 0.14, 0.078, 0.037, 0.014, 0.003, 0.0002 pt, each smaller than the last, then rest exactly;
  - the same at 120 Hz and at 0.3 and 1.6 s. Way back at 0.32 s, the lowest point drawn below the bar over the last 25% at 60 Hz: 0.31, 0.089, 0.013, 0.0004, 0.
  - With a stretch (slider, none by default) the pill turns once after the break and slows into place, last step under 0.2 pt at 60 Hz. backend-rune builds;
  - its scene tests 3/3;
  - typecheck clean;
  - structure tests 3/3;
  - prototype unit tests 39/39.
  - The first run caught the content still showing when the pill met the bar on the way back; the return now waits 40 ms for the fade.
- 2026-12-21T04:26Z Remote behaviour, liquid part, on 641cc51f:
  - 12/12 pass, among them the new liquid.content-follows (content's ink middle on the pill's middle down, the same across at 3 samples; static here, no GPU), liquid.plain-is-the-pill (no GPU: the pill at rest and nothing else black below the bar, read from pixels) and bind.starts-at-source (a square bound to a value set before it was added is drawn at 160, its value, from its first frame).
  - The same check with the view.rs fix switched off in the container: FAIL, the square at 120 (its place). Mac pictures: the renderer is building in a target folder of my own.
- 2026-12-21T04:40Z Mac pictures (our renderer, off-screen, scale 1 and 2, light and dark) read: the rest place, the content inside the pill moving with it, the neck and its break, the way back, the magnified ends.
  - They showed one fault, now fixed in ccfb7e39:
  - in the stills, where a column of liquids stands one under another, the scene took another cell's pill for its own when its own was wholly inside the bar (a black column under the bar at 0%);
  - a pill is now looked for only where it reaches into its own slot.
  - Pushed ccfb7e39 without [skip ci]; the branch merges cleanly with main. Waiting on the workflow run.
- 2026-12-21T05:05Z Workflow run 50729763539 on ccfb7e39 passed: build, macOS compile, unit tests and pictures, conformance, both behaviour shards (arm64; x86_64 not asked).
  - The run took about 23 minutes, bounded by behaviour-2 at 17m19s, not the usual 14 to 15. Finished on my side and ready for review; the feel is the owner's to judge.
- 2026-12-21T05:05Z Landed on main (signed, 53cdbb18) from ccfb7e39; run 50729763539 read by the coordinator: 8 of 8 green on arm64. The Mac module is being rebuilt; the owner's canvas is reopened on it afterwards.
  - New defaults, each a proposal with its slider kept: way out 0.4 s, way back 0.32 s, no stretch, the neck breaks at 60%, the content starts appearing at 15% of the way out and travels inside the pill.
  - Not verified: how the motion feels, GPU time per frame, x86_64.
- 2026-12-21T05:09Z Coordinator reopened the owner's canvas on the rebuilt module (253 of 253 entries, no errors) and rendered the pill's stills from main: the content is inside the pill from 30% of the way out, the neck thins and breaks at 60%, the way back empties the pill before it meets the bar, and the end's old and new curves are shown magnified.
- 2026-12-22T00:15Z done

## Result

Closed as superseded (board review, 2026-12-22).
The liquid pill is on main (71fe8485, then 53cdbb18 with the owner's changes) and stays in the canvas to compare.
The owner chose the now-playing motion for the system overlays instead (T344).
The pill's ends continue in T347.
Not measured: GPU time per frame.
