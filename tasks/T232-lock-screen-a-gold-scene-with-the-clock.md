---
id: T232
title: Lock screen: a gold scene with the clock inside it, moving rays, and a zoom through the grains at sign-in
status: done
owner: scenes agent
area: kit
created: 2026-12-19
updated: 2026-12-22T00:15Z
parent: T223
---

## Goal

The owner, 2026-12-18, on seeing the dust (T223): "Dust animation is MUCH better than first try. Let's keep this one around and let's try another with: More of a gold look. More shinny particles.

Integrate the time in the 3D scene so that it reacts to the particles and they're in front and behind. The rays of light should also animate.

Look at this for reference: https://www.youtube.com/watch?v=32WxbXS1YQI. When logging in, we should slightly zoom through the particles as it fades out and the desktop zooms in."

The sign-in motion is asked for by the owner, so it is a named exception to "no entrance animation by default".

## Choice

The second lock screen scene is in your canvas: Prototypes / Desktop, 'Lock screen (compare)' now opens on the gold (the dust you asked to keep is unchanged, one click away in the Background switch).
What you asked for:
a gold look with shinier flakes that flare as they turn;
the time inside the scene (flakes near the clock's depth part around the digits and catch their light, some pass in front, the rays take the digits' shadow; the time stays real text);
rays of light that wander and shimmer;
and at sign-in the camera moves forward through the flakes while the lock screen fades and the desktop scales in from 94% (press a key or click, then sign in; knobs for its length, how far it travels and where the desktop starts).
Four more entries: the gold around the clock, at four moments, its rays/shine/density, and the sign-in held at four moments.
Tell me what to change in a note, or pick.

1. Good: the gold is the lock screen's background, keep the dust as an alternative
2. Right direction: changes in a note
3. Prefer the dust: keep the gold as the alternative

## Answer

- 2026-12-21T02:49Z option 2: Right direction: changes in a note; Said to the coordinator in conversation, 2026-12-21, in three parts. (1) 'I do prefer the new changes we've made. The shimmering and everything is nice, but I think I preferred when we match the color to the selected avatar so we can go back to this. Also, the sun rays look a little bit artificial. There's like, I don't know, the way they're positioned and everything, their sizes. Looks very arbitrary, not really like real sun rays, and also the interactions with the time are completely wrong. I don't want the gravity of the particles to be affected by the time. I just want to have like particles that comes in front of the time and behind the time, and not have their gravity affected, but just have the lighting on the time, depend on the sun rays and the particles. I don't want the time to be all white. I want it to be like as if it was part of the scene.' (2) 'Take some inspiration from the PS5 home screen with some particles being way closer to the camera. Make sure to closely look at the video I sent the other day.'

## Done when

- [ ] A second scene beside the dust, which stays as it is: gold, with shinier grains (glints), drawn by our own GPU code at the display's rate; shown in the lock screen's background switch with knobs
- [ ] The clock is part of the scene: grains pass in front of it and behind it and react to it; the time stays readable and stays in the accessibility tree
- [ ] The rays of light move; the reference the owner gave is studied and what was taken from it is written down
- [ ] At sign-in the view moves slightly forward through the grains while the lock screen fades and the desktop zooms in; tried in the live entry;
  - no per-frame work in the interface; reduced motion and no GPU have a plain form
- [ ] Stills at fixed moments, frame cost on a GPU, checks; the dust and the entries already shown unchanged; looked at by the coordinator on main and put to the owner

## Log

- 2026-12-19T01:34Z started
- 2026-12-19T01:35Z Reference studied: a 40 s concept video of a console's boot screen and home screen (its page, its thumbnails and its storyboard of one frame a second; nothing of it kept).
  - What it shows: black, a logo, then a deep teal-blue dark with one huge soft glow and sparse specks fading in (about 5 to 7 s);
  - then the look that stays: a warm neutral ground (champagne, gray-brown, darker toward the corners) lit by a fan of three or four soft spotlight cones from one source above the top-left corner, spreading down and to the right, visibly volumetric, their edges soft;
  - a diagonal river of small bright specks across the middle of the screen, dense, sparkling (single bright points, not discs);
  - and in front, a few large out-of-focus discs, cream to white, a few warm rust ones, drifting slowly across, some very large and faint. The interface sits on top of all of it.
  - Pace: slow, a disc crosses a fraction of the screen in several seconds; the cones barely move. What I take: (1) palette, warm cream-gold light on a dark warm-gray ground, not saturated yellow;
  - (2) rays as a fan from one source off-screen, each cone's strength wandering slowly and independently, with shimmer of the dust inside them rather than of the cone itself;
  - (3) two populations: a river of tiny sharp sparkling specks (the glints) in the middle distance and few big soft discs near the camera;
  - (4) grains read as shiny because most are dim and a few flare to points, not because all are bright.
  - Where I differ: the river crosses the middle where our clock is, so it is the clock's depth: specks pass behind and in front of the digits there.
- 2026-12-19T01:35Z Clock decision (before building). Neither of the two readings exactly: the clock stays an ordinary text element drawn by the interface, and the scene is drawn as two layers around it.
  - A back layer (the scene element, under the clock in paint order) draws the ground, the rays and the grains deeper than the clock;
  - a front layer (a second element of the same scene, params layer=1 and the same group number, above the clock) draws only the grains nearer than the clock, additively, transparent elsewhere.
  - So grains pass behind and in front of the time; the time stays real text (accessibility, any locale and time format, 12-hour, other numerals), crisp, and without a GPU it is simply the clock.
  - For the scene to react, it takes the clock's shape: a new optional prop, shape, naming an element by its id;
  - the compositor repaints that element alone into a mask texture of ours with the renderer's existing call for painting one keyed subtree (paint_subtree_at_scale, then draw_scaled_range_with into our own view; no renderer change),
  - only when its text or place changes (once a minute), and blurs it in two passes into a soft field.
  - From it: the flow parts around the digits (the field's gradient bends the grains), grains near the digits pick up light,
  - the digits cast shadows down the rays (a short march toward the light in the composite), and the front layer is held to a contrast floor over the digits (its grains at most 25% there).
  - Interface: additive only. Two numbers in params (layer, group) and one optional string prop (shape); the dust and the liquid overlay need nothing.
  - Cost: one subtree repaint and two small blur passes a minute; per frame, a few texture samples.
  - Recommended over a baked digit atlas (numbers only, but no locale, no 12-hour, the clock drawn twice) and over the scene drawing the text from a texture in place of the element (the time leaves the interface; legibility and the no-GPU form become the scene's problem).
  - First version, for a run soon: the gold scene with glints, bloom and moving rays, no clock or sign-in yet.
- 2026-12-19T01:45Z First version pushed for a run (gold and rays; no clock or sign-in yet): kit/t232 at ecc2d534 (origin/main merged, clean), workflow run 50427251041 with the macOS job.
  - New scene gold beside the dust (the dust's shader, pipelines and numbers untouched): 6,000 to 30,000 flakes, each tumbling on two spins of its own (closed form in time) and flaring when a face turns to the half-way between the light and the eye;
  - diffuse in gold, flares near white; bloom from three passes of our own at a quarter size;
  - a river of flakes across the middle; a fan of four rays from beyond the upper left, each wandering in angle and strength on its own slow periods, with a shimmer running down its length;
  - warm dark ground, cream-gold rays. Knobs in the live entry (the switch now starts on Gold): rays, shine, with depth of field, brightness, density, speed.
  - New entries: the gold at four moments; the gold's rays, shine and density. Remote checks: type check, 32 unit tests, the addon, 10 lock screen entries snapshotted, picture checks pass;
  - the gold's stills drawn on the build machine's software GPU look as designed (flares visible and the shine knob distinct).
- 2026-12-19T02:04Z Clock in the scene and sign-in, first build (pushed to kit/t232, [skip ci] while tuning): a scene may take an element's shape (new optional 'shape' prop, the element's id; SceneView 'shapeOf');
  - that element's instances are marked and the gold repaints it alone into a mask when its glyphs change, blurred into a field.
  - Two gold elements around the clock's time: back (layer 1, under it) and front (layer 2, after it, additive, held off the digits' pixels).
  - The flakes near the clock's depth part around the field and pick up its light; the rays take its shadow. Sign-in: params enter/enterLength/travel/enterAt;
  - the compositor notes its own clock on the first frame and the camera moves forward in closed form, near flakes streaking; the lock screen fades on a renderer spring;
  - the desktop prototype mounts behind at its start scale and springs to 1. Live entry knobs: sign-in length, travel, desktop start (smaller/larger/none), hold at, reduce motion.
  - Remote run 20261219-015442-143c: build ok, all picture checks pass. Workflow run 50427251041 (first version): build, macOS, conformance, both behaviour shards green; unit-pictures still running.
  - Noted the coordinator's rule on scenes without a GPU (plain form, window painter unchanged): the gold's plain form is its fallback color, the front layer transparent, the sign-in a cross-fade.
- 2026-12-19T02:18Z Clock and sign-in checked on the macOS test VM's GPU (Metal, offscreen snapshot at scale 2):
  - the gold around the clock (flakes clustered and lit around the digits, none over them, the time and date legible), the four moments, the rays/shine/density grid,
  - and signing in held at 0/25/50/75% (the lock screen fading with the scene honoring the fade, the flakes streaking past, the desktop scaling in from 94%).
  - Frame cost on the VM's GPU, 1920x1080, medium, moving, 3 s recorded: gold 180 frames, interval median 16.5 ms, p95 19.8 ms, one frame of 32.7 ms; encode median 0.40 ms (p95 0.46), update 0.16 ms.
  - The dust in the same session: interval median 16.7 ms, p95 19.6, max 20.2; encode 0.27 ms, update 0.09 ms. The VM reports no GPU use, so the GPU's own time is not measured.
  - Remote 20261219-020843-67f3: build ok, all picture checks pass. Merged origin/main (clean) and pushed ad66a953 for a workflow run.
- 2026-12-19T02:40Z Workflow run 50430786601 (ad66a953, main merged): build, macOS, both behaviour shards green. unit-pictures failed on the new 'signing in held at four moments' entry only: label and ring checks read through the two blended screens (desktop at 94-98% under the lock screen at 25-75% opacity);
  - now listed as not held, with the reason.
  - Conformance failed on first-frame for 'A, B and C over each background' (dust, unchanged; 1 of 3 samples changed between frames): the known issue of a scene moving a window from the CPU painter to the software GPU, which the coordinator's new rule and T226's change remove.
  - Scene unit tests (3) pass on the remote. Pushed 137f0a49 for a new run.
- 2026-12-19T02:57Z Merged origin/main with the liquid overlay and the rule for scenes without a real GPU (121ba08e): the gold's plain form is declared in the same place as the dust's and the liquid's (the ground's color; the front layer over the clock nothing, so the clock is ordinary; the sign-in, the plain fade).
  - Type check and the scene unit tests pass on the remote.
  - On the macOS test VM's GPU, every lock screen entry the owner has seen was snapshotted at main and at the branch and compared pixel by pixel: the dust's two entries, A/B/C over each background, people, field/controls, corners and the frame-cost entry are identical (0 pixels differ);
  - only the live entry differs, by design (it opens on the gold now, and its notes changed; the dust is still in its switch). The gold's stills repeat exactly at the same commit.
  - Workflow run 50434204440 on 121ba08e in progress.
- 2026-12-19T04:14Z A wait found by the coordinator: the agent waited more than an hour on a notification for run 50434204440, which had ended in failure before 03:10Z; two messages sat unread meanwhile.
  - Stopped and resumed with the run's result: one check fails, first-frame on the new entry 'signing in over the gold, held at four moments' (still changing at 764 ms on the runner's CPU painter; a held entry must be still from its first frame).
  - The agent's waits for a run now end after 30 minutes with one status call.
- 2026-12-19T04:14Z Time lost: waited on workflow run 50434204440 with an open-ended wait on a notification; the run had failed before 03:10Z and the wait did not end, about an hour lost.
  - From now on a run's wait ends at its usual length plus ten minutes, then one status call.
- 2026-12-19T04:14Z Status: run 50434204440 (121ba08e) failed only conformance first-frame.entries, on the new 'signing in over the gold, held at four moments' entry (1 of 5 samples, 408 elements unsettled at 764 ms).
  - Everything else green (build, macOS, unit-pictures, both behaviour shards).
  - Not waiting on anything: reproducing now on the remote with the first-frame check on that entry alone, then one fix; if that first fix does not pass, I stop and the gold lands first in two parts.
- 2026-12-19T04:16Z Found and fixed the first-frame failure: in the held sign-in entry the desktop under the lock screen showed Messages, whose thread settles its scroll after it opens (the unsettled elements were all in lock-desktop-0-messages-thread).
  - The held entry now shows the Files window alone (as the launcher's entries do); the held moment itself was already the initial state with no transition.
  - Reproduced on the remote with the first-frame check on that entry (failed at t=354 ms), then passed three times after the fix.
  - Merged origin/main (no conflict) and pushed 069ddcdc at 04:16Z for one run with the macOS job.
- 2026-12-19T04:19Z The push of 069ddcdc started no run (the merge and an empty commit touch nothing under kit/ against the branch's last push); started one by hand with the macOS job at 04:19Z.
  - VM comparison at 069ddcdc against main: every lock screen entry the owner has seen is still identical (0 pixels), the live entry differs by design.
- 2026-12-19T04:38Z Workflow run 50442597289 on 069ddcdc (main merged) passed: build, macOS, unit-pictures, conformance (first-frame included), both behaviour shards. Finished for review; the coordinator lands it.
- 2026-12-19T04:41Z Landed on main as e9e865ac (branch run 50442597289 read: every job green with macOS, first-frame included; the held sign-in entry's failure was the Messages thread under the lock screen settling its scroll, and the entry now shows the Files window alone).
  - Merged tree type-checked, structure and style tests 10/10; nothing outside the backend names the renderer.
  - Mac module rebuilt (55 s), the owner's canvas and Tasks app reopened (healthy, 233 entries; recording rec-64);
  - 454 of 458 pictures equal the set from before: the motion loops, and the live lock screen entry, which now opens on the gold with the dust in its switch.
  - The coordinator read 'the gold around the clock' and 'signing in held at four moments' drawn on the Mac's GPU.
  - The agent's comparison on the macOS test VM's GPU: every lock screen entry the owner had seen is identical, the dust included.
  - Frame cost there: median interval 16.5 ms, encode 0.40 ms (the dust 0.27 ms). The owner is asked in the inbox.
- 2026-12-19T04:41Z asked: The second lock screen scene is in your canvas: Prototypes / Desktop, 'Lock screen (compare)' now opens on the gold (the dust you asked to keep is unchanged, one click away in the Background switch).
  - What you asked for: a gold look with shinier flakes that flare as they turn;
  - the time inside the scene (flakes near the clock's depth part around the digits and catch their light, some pass in front, the rays take the digits' shadow; the time stays real text);
  - rays of light that wander and shimmer;
  - and at sign-in the camera moves forward through the flakes while the lock screen fades and the desktop scales in from 94% (press a key or click, then sign in; knobs for its length, how far it travels and where the desktop starts).
  - Four more entries: the gold around the clock, at four moments, its rays/shine/density, and the sign-in held at four moments. Tell me what to change in a note, or pick.
  - (1: Good: the gold is the lock screen's background, keep the dust as an alternative; 2: Right direction: changes in a note; 3: Prefer the dust: keep the gold as the alternative)
- 2026-12-21T02:07Z reworded: The second lock screen scene is in your canvas: Prototypes / Desktop, 'Lock screen (compare)' now opens on the gold (the dust you asked to keep is unchanged, one click away in the Background switch).
  - What you asked for: a gold look with shinier flakes that flare as they turn;
  - the time inside the scene (flakes near the clock's depth part around the digits and catch their light, some pass in front, the rays take the digits' shadow; the time stays real text);
  - rays of light that wander and shimmer;
  - and at sign-in the camera moves forward through the flakes while the lock screen fades and the desktop scales in from 94% (press a key or click, then sign in; knobs for its length, how far it travels and where the desktop starts).
  - Four more entries: the gold around the clock, at four moments, its rays/shine/density, and the sign-in held at four moments. Tell me what to change in a note, or pick.
  - (1: Good: the gold is the lock screen's background, keep the dust as an alternative; 2: Right direction: changes in a note; 3: Prefer the dust: keep the gold as the alternative)
- 2026-12-21T02:49Z answered: option 2 (Right direction: changes in a note); Said to the coordinator in conversation, 2026-12-21, in three parts.
  - (1) 'I do prefer the new changes we've made. The shimmering and everything is nice, but I think I preferred when we match the color to the selected avatar so we can go back to this.
  - Also, the sun rays look a little bit artificial. There's like, I don't know, the way they're positioned and everything, their sizes.
  - Looks very arbitrary, not really like real sun rays, and also the interactions with the time are completely wrong. I don't want the gravity of the particles to be affected by the time.
  - I just want to have like particles that comes in front of the time and behind the time, and not have their gravity affected, but just have the lighting on the time, depend on the sun rays and the particles.
  - I don't want the time to be all white. I want it to be like as if it was part of the scene.'
  - (2) 'Take some inspiration from the PS5 home screen with some particles being way closer to the camera. Make sure to closely look at the video I sent the other day.'
- 2026-12-21T02:50Z Correction to the answer's wording: the feedback came in two parts, not three.
- 2026-12-21T02:51Z started
- 2026-12-21T02:52Z Also given to this task's agent, as a separate commit: the owner's layout feedback of the same day (one person in the middle; one bar at the top right with every indicator and control; the other people as small avatars to its left), noted on T205.
- 2026-12-21T02:52Z Restarted on the owner's feedback of 2026-12-21 (color from the chosen person, rays like real sunlight, the clock lit by the scene and no effect on the flakes' motion, near flakes as in the reference).
  - Also taken: the coordinator's layout trial for the same files (one person in the middle, one bar at the top right with indicators, power and the other people as small avatars), as a separate commit on kit/t232-scene.
- 2026-12-21T03:00Z Reference video fetched and studied frame by frame inside a container (40 s, 1920x1080 at 60 fps; one still a second, runs of consecutive frames at 2 and 6 a second, crops at full size, pixel values measured);
  - kept only under the main checkout's gitignored build/, nothing of it tracked. What it shows: the light is one source just above the top edge, about a sixth of the way in from the left;
  - a bundle of shafts fans down and to the right from it, wide and soft, with fine streaks of brighter and darker light inside the bundle (light through gaps, not separate cones), a fairly defined outer edge on the left and fading out by about half the height;
  - the shafts barely move over the 40 s.
  - The ground is a lifted warm gray (sRGB about #2c292e in the middle, #50-#60 on the lit left, a lighter hazy band along the bottom like lit floor mist), falling to blue-black at the far right corner.
  - Every particle is an out-of-focus disc (flat fill, soft edge, a slightly brighter rim, a few with a sharp hot spot), in three depths: far, tiny discs of 3 to 8 px, dense, in a river rising from lower left to upper right;
  - mid, discs of 10 to 40 px in cream, pale olive, white, taupe and rust; near, a few huge faint discs of 200 to 500 px that fade in and out over two or three seconds as they pass.
  - Discs drift only a few pixels a second; what moves is their brightness: each brightens and dims over about half a second to a second and a half, many at once, the brightest reaching white.
  - A large rust disc with a colored fringe stays nearly still (a lens ghost). Palette nearly neutral.
  - Pace: slow.
- 2026-12-21T03:32Z Gold, iterating by eye on the macOS test machine's GPU (eight rounds of stills so far): first round was blown out (shafts far too strong);
  - shafts now laid out by angle in the light's plane so they fan from one point above the top-left edge as parallel light does in perspective; forward scattering g=0.6;
  - bloom of a flare capped and its blur tapered (a flare's glow showed as a square); a separate wide aperture for the motes near the lens;
  - the far field lifted so it reads as points. Proof so far: the scene with the clock and with an empty clock differs only inside the clock's box (0 pixels outside, at 40, 60 and 140 s, scales 1 and 2).
- 2026-12-21T04:04Z Frame cost of the gold on the macOS test VM's GPU (Metal, live canvas, 4 s each; asked the agent using that VM's screen to keep off it for those minutes): medium 1920x1080, 60 fps, interval median 16.7 ms, p95 19.6, longest 20.1;
  - encode 0.32 ms median; 0.09 cores. High 1920x1080: 60 fps, longest 36.0 ms once.
  - Medium 2560x1440: 60 fps, longest 20.4. Live entry (both layers, the time drawn by the scene, 1440x900): 60 fps, longest 22.7 ms, encode 0.27 ms, 0.08 cores.
  - Still: one frame, then nothing. Unit tests of the scene (7) pass on the remote machine; typecheck passes.
- 2026-12-21T04:16Z Layout D (the owner's trial on T205, built as a separate commit on kit/t232-scene):
  - one person in the middle with the field, no row;
  - one bar at the top right named System holding the other people (28 pt pictures, chosen person not among them, up to five, beyond five four and a +n menu of the rest), the network, the battery, accessibility, the keyboard layout and power;
  - nothing at the bottom.
  - The live entry opens on D; A, B, C unchanged on the switch. New still entry 'Lock screen: one person, a bar at the top right' (1, 3, 8 people).
  - New behaviour check lock_bar_checks (8 people): all 8 checks pass on the remote machine, and the existing lock checks
  - (14) still pass. Gold: dust stills byte-identical to main at scale 2; scene unit tests
  - (7) pass; typecheck passes. Workflow run 50726853495 started (dispatched by hand: the head commit is docs only).
- 2026-12-21T04:35Z Run 50726853495 (arm64 and macOS):
  - behaviour-1, behaviour-2, conformance and macOS passed;
  - unit-pictures failed on two things of mine: the component structure check (sections out of order in goldBackground.tsx and otherPeople.tsx) and the picture check crashing on layout D's entry (a full-size crop of a whole screen put boxes outside the picture).
  - Both fixed in 27d6f85d (the bar now drawn alone at full size) and pushed.
- 2026-12-21T04:50Z Run 50729121833 (on 27d6f85d), cancelled by my next push:
  - npm tests now pass (the sections' order is fixed);
  - unit-pictures still failed: the pictures check stopped on a control wholly outside 'the clock in the light, at four moments' (a full-size part of a whole screen, the bar and power cut off), a failure the earlier crash had hidden.
  - Fixed in 431b653f: the check leaves out a control wholly outside its entry's picture, as it already did for rows. Pushed; a new run is under way.
- 2026-12-21T05:20Z Third failed run (50730887105 on 431b653f): the stage check on two stills entries.
  - 'the clock in the light, at four moments' showed a whole screen at an offset, so its controls lay outside the stage. Now built from the screen's own layers (the scene under the time, the time, the scene's near part over it), placed as the screen places them: nothing outside the stage, pictures as before.
  - The live entry's notes ran past its stage after D's note was added; shortened, the last note corrected for D.
  - The change to the check in 431b653f is reverted.
  - Layout D at scale 2: the U.S. pill and the +n pill read 0.35 to 0.38 pt high, the known offset already held for the keyboard layout pill; that rule now names D's entry and its +n pill (narrow pattern, only -0.3x).
  - Checked first on the remote machine: the lock screen entries' snapshots at scale 1 and 2 and checks.mjs, 0 failures (run 20261221-051533-0e42); typecheck and the component structure test pass.
  - Head f71d49ca, workflow run 50734356400.
- 2026-12-21T05:43Z Run 50734356400 on f71d49ca read by the coordinator: green, 8 of 8, the pictures check included. Not landed: the liquid pill landed on main meanwhile (53cdbb18) and both change how a scene marks the element whose shape it takes (scene.rs); the conflict is one of meaning, so it went back to the agent to merge main, keep both, check the pill's pictures identical and the lock screen's again on the remote machine, and push once.
  - Cost: a fifth run. Cause: two branches changing the same renderer file for half a day; the second to land pays. Noted for the performance review: tell agents sharing a Rust file about each other when the second starts.
- 2026-12-21T05:49Z Merged main (the liquid pill, 53cdbb18) into kit/t232-scene: head 8f8c136e.
  - One conflict, scene.rs's shape_mark: the gold keeps a mark per shape id (from 0x6b5c_1000 up); an id that is a liquid's pill gets liquid::SHAPE_MARK (0x6b5c_0003) as on main. A gold mark can never equal the liquid's or a slot's mark; a new unit test registers two gold shapes and a pill and finds each.
  - The glyphs left out for the gold's front layer are only those of gold marks, so the pill is drawn as on main.
  - Checked on the remote machine (20261221-054522-27ab): scene tests 8 pass; the lock screen's and the liquid's pictures and checks at scale 1 and 2 pass; the behaviour parts liquid, lock and lock_bar pass; the liquid's 8 stills are byte-identical to main's (42da294d).
  - Workflow run 50738167295 dispatched on 8f8c136e.
- 2026-12-21T06:14Z Run 50738167295 on 8f8c136e (the merge with main) is green, 8 of 8 arm64 jobs and macOS.
  - The scenes agent's work is finished; the task is left for the coordinator to land and mark.
- 2026-12-21T06:15Z Run 50738167295 on 8f8c136e read by the coordinator: green, 8 of 8. Not landed again: the pressable context (D212, cd92f5df) landed on main while it ran and changed the lock screen's files (a menu's trigger is a plain element; the tiles start from Pressable), one textual conflict in lockControls.tsx and more that would not type-check. Back to the agent for one more merge; every other landing that touches the lock screen or the scene code is held until this one is in.
  - The coordinator opened the still of the live entry from the agent's run (build/t232/shots/final2 in the main checkout): layout D over the scene in the chosen person's color, the bar at the top right with two small avatars, the time lit by the scene with flakes in front of it, a large near mote.
  - For the performance review: this branch has now paid three merges with main in one evening. A long branch in files that other landings touch should merge main at each landing it is told about, not at the end.
- 2026-12-21T06:21Z Merged main again (the pressable context, cd92f5df, D212; the animated number; the reconciler fix): head a62d346c.
  - lockControls.tsx: main's menu triggers as plain elements, kept inside D's shared controls value.
  - Layout D's small avatars now start from tiwi(Pressable) (label, isFocusable false, testID, onPress); the +n menu's trigger is a plain element. No old form (spread trigger props, pressable()) is left in the branch's files.
  - Remote 20261221-061554-c20d: typecheck and the structure test pass; scene tests 8 pass; the lock screen entries' pictures and checks at scale 1 and 2 pass; behaviour lock and lock_bar 0 failures.
  - Workflow run 50742178927 dispatched on a62d346c.
- 2026-12-21T06:45Z Run 50742178927 on a62d346c (merged with main after the pressable context) is green: all arm64 jobs and macOS.
  - Ready to land; the scenes agent's work is finished.
- 2026-12-21T06:46Z On main as d3b4e083, on run 50742178927 read by the coordinator (8 of 8 on a62d346c). The canvas's module is being rebuilt on the Mac from main; the coordinator looks at the live entry from main before the owner is told.
- 2026-12-21T06:55Z Looked at from main by the coordinator: the live entry rendered off screen from the main checkout at d3b4e083 (build/kit-mac/look-lock): layout D over the scene in the chosen person's color, the bar at the top right, the time lit by the scene. The owner's canvas was reopened on the new module at 06:47Z; the Mac's display has been off since 06:07Z, so its window fills in when the display turns on (the renderer applies what it is sent on the next frame).
- 2026-12-22T00:15Z done

## Result

Closed as superseded (board review, 2026-12-22).
The gold lock screen is on main as d3b4e083. The scene takes the chosen person's color, the rays follow the reference, and the time is lit by the scene. Layout D is in place.
Checked on run 50742178927, and looked at from main by the coordinator.
The owner's next changes are being made in the design round, T310.
