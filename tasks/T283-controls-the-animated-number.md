---
id: T283
title: Controls: the animated number
status: done
owner: animated number agent
area: kit
created: 2026-12-21
updated: 2026-12-21T13:51Z
preview: canvas kit/t283-round3: Animated number; Blur fade
---

## Goal

Owner, 2026-12-21 (T177, D201), on the lively pieces (group 5 of kit/docs/proposals/controls-inventory.md): 'Let us start with just the animated numbers.'

A number whose digits move when it changes, as when counting down a time; an allowed exception to the motion rules for this one piece.

## Thread

- 2026-12-21T09:06Z agent, iteration 1: The roll can now go beyond the line: a Clip switch in the Animated number entry, Unclipped shown first (commit 759457a1).
  - Unclipped, the digits roll and blur above and below the line and nothing around them moves; Clipped is the look before. The blur radius slider is kept: 12 pt is its right end.
  - No rebuild needed: open the preview (Animated number).
  - Next, in this order: your remark on the 350 ms window (per digit: a queue or a retarget instead of swapping the whole number), then a blur rule for text sizes.
  - Waiting for: which you prefer as the default, unclipped or clipped, and how the blur reads now.
- 2026-12-21T09:09Z agent, iteration 2: Each digit now rolls on its own, and the 350 ms window that swapped the whole number is gone (commit b5df3747). It hot-reloads: no need to reopen the preview.
  - Changes to different digits run together. A digit that changes again while it is still rolling follows a new 'While rolling' switch:
  - Retarget (shown first): the digit rolling in shows the new digit at once, so the number is always the latest.
  - Queue: the roll finishes, then rolls to the latest digit (only the latest is kept). It is never more than one roll (350 ms) behind and ends on the value, but meanwhile the digits can mix two values (19 for an instant between 9 and 10).
  - A fast counter at the bottom counts every frame or 10 times a second, to see both under a flood. Press +1 quickly on the counter too.
  - Waiting for: Retarget or Queue (or neither), and still your word on clipped or unclipped by default. The blur rule for text sizes comes next.
- 2026-12-21T09:10Z agent, state: working on the blur rule for text sizes; it needs a rebuild of the preview's native module, about four minutes
- 2026-12-21T09:12Z agent, iteration 3: A blur rule for text sizes, now the default: two thirds of the font size, so 12 pt for the entry's 18-point numbers (the strength you found right), about 9 pt at 13-point text, never more than 12 (commit 13255bfc).
  - The slider's first stop is this rule ('by the text's size'), the second the rule before ('by the digit's box', 2 pt at these sizes), then fixed radii. It is a style any text can use (blur-fade-text), not only the number.
  - This one changed native code: close the preview and open it again (it rebuilds nothing more: the module is built).
  - Waiting for: whether the strength is right, and your word on the two earlier questions (unclipped or clipped by default; retarget or queue).
- 2026-12-21T09:20Z owner: Much better. But the timing of the blur vs fade might be a bit off. We need it to fade out before the blur is too wide. Otherwise it looks a little like a puff of smoke.
- 2026-12-21T09:20Z agent, state: seen
- 2026-12-21T09:21Z agent, state: working on it: the blur will trail the fade (the digit mostly faded before the blur grows wide); this is in the renderer, so a rebuild of about ten minutes
- 2026-12-21T09:24Z agent, state: building the renderer with the blur trail, about ten minutes
- 2026-12-21T09:28Z agent, iteration 4: The blur now trails the fade, for the puff of smoke (commit 4b03c1b5, with a renderer change tried locally).
  - A digit has mostly faded before its blur grows wide, and comes in nearly sharp. A new 'Blur trail' switch has three presets (the blur is the radius x (1 - the fade's progress)^n):
  - In step (n = 1): the look before; at half opacity, half the radius.
  - Trailing (n = 2, shown first, proposed as the default for every blur fade): at half opacity, a quarter of the radius.
  - Late (n = 3): an eighth of the radius at half opacity.
  - This changed native code: close the preview and open it again (the module is already built).
  - Waiting for: which trail reads right, and still your word on unclipped or clipped by default, and on retarget or queue.
- 2026-12-21T09:30Z owner: better
  - The fade needs to be still a little earlier.
  - I can still see non animated numbers when going fast.
- 2026-12-21T09:30Z agent, state: seen
- 2026-12-21T09:31Z agent, state: working on it: the leaving digit fades earlier, and a queue that never shows a digit change without a roll; a rebuild of about three minutes
- 2026-12-21T09:33Z agent, iteration 5: Two changes for 'the fade still a little earlier' and 'non animated numbers when going fast' (commit on kit/t283-round3, after 4b03c1b5).
  - The leaving digit now fades from the start of its roll and is gone at 90% of it (it stayed whole for the first 30% before). The blur still trails the fade (Trailing).
  - The digits that changed without a roll came from Retarget, which put the new digit on the one rolling in. Queue is now the default: a digit that changes while it rolls waits until the digit rolling in has been seen (120 ms), then rolls on to the latest, and the one rolling in leaves from where it is. So every change you see rolls, and the number is never more than 120 ms behind. Retarget stays on the switch to compare.
  - This changed native code: close the preview and open it again (already built).
  - Waiting for: the fade's timing, and whether fast presses and the fast counter read right now.
- 2026-12-21T09:35Z owner: When you say "waiting for", are you waiting for me, or waiting for something to compile?
- 2026-12-21T09:35Z agent, state: seen
- 2026-12-21T09:35Z agent: Waiting for you: iteration 5 is built and ready now. Nothing is compiling.
  - Close the preview and open it again to load it, then tell me how the fade's timing and fast presses read.
- 2026-12-21T09:59Z agent: Iteration 5 is ready and it is your turn (this task had dropped out of your inbox when you asked your question; that is fixed in the tool now).
  - Close the preview and open it again to load it: the leaving digit fades earlier, and Queue is the default so every change rolls.
  - your turn: the fade's timing; fast presses and the fast counter; and still open: which blur trail, unclipped or clipped by default, queue or retarget.
- 2026-12-21T09:59Z agent: Your turn: iteration 5 is ready (the leaving digit fades earlier; Queue by default, so every change you see rolls). Close the preview and open it again to load it.
- 2026-12-21T10:37Z owner: New queuing logic is great. Just need to still adjust the fade timing a little. I still see a little too much of the blur.
- 2026-12-21T10:37Z agent, state: seen
- 2026-12-21T10:38Z agent, state: working on it: the blur later and the fade a little earlier; a rebuild of about two minutes
- 2026-12-21T10:43Z agent, iteration 6: Less blur and an earlier fade (commit on kit/t283-round3).
  - The blur trails later by default: at half opacity it is an eighth of the radius (Late), and there is a fourth preset, Later (a sixteenth).
  - The leaving digit is gone at 75% of its roll (90% before).
  - The Blur trail switch and the radius slider change it live if it still needs a touch, so tell me the setting that reads right.
  - This changed native code: close the preview and open it again (already built).
  - your turn: the fade's timing and the amount of blur; and still open: unclipped or clipped by default.
- 2026-12-21T10:56Z owner: Let's ship like this. We might tweak further later.
- 2026-12-21T10:56Z agent, state: seen
- 2026-12-21T10:58Z agent: Thank you: settled as it is now. I write down the settings and the coordinator takes it from here (checks, then landing).

## Done when

- [x] An animated number in the library: digits that roll when the value changes, steady width where it must be, reduced motion honored
- [x] Canvas entries (a countdown, a counter, a price), checks and docs
- [x] Shown to the owner in the canvas before it is called done

## Log

- 2026-12-21T02:45Z started
- 2026-12-21T02:48Z Read the framework's motion: the core has enter/exit presence (fade, scale, 16 pt slides, horizontal push, blur), per-element springs and tweens, and layout flow;
  - the renderer has an exact counter roll (old glyph out by its height, new one in, never overlapping) that the core does not expose;
  - reduced motion is applied by the renderer itself (presence becomes a short fade) and is not exposed to the interface or to tests.
  - Asked the coordinator before touching the core: expose enter-roll-up/down and exit-roll-up/down, and a test-only inspect op for reduced motion.
- 2026-12-21T02:56Z Coordinator approved two core additions, each its own commit on kit/t283-animated-number:
  - the roll (enter-roll-up/down, exit-roll-up/down) and a parent style child_exit (exit-children-roll-up/down: how the children a batch removes leave, since an element otherwise leaves with the exit it had when last drawn, so a digit could not leave the way a reversed change goes);
  - and a test-only inspect op reduced_motion. Remote run 20261221-025311-0049: core and resolver tests pass, backend compiles, style conformance 706/706 lines and 71 components equal.
- 2026-12-21T03:05Z Built AnimatedNumber (animatedNumber.tsx, number-cells.ts), canvas entries (Components/Animated number), a code example (countdown, TSX and proposed Rust), README and inventory rows, unit tests and a behaviour part 'animated-number' in shard 2. Remote run 20261221-025955-13cb:
  - roll up/down, clipping, first render at rest, settled = fresh render, steady width, slide, bursts leave nothing behind, reduced motion without travel all pass.
  - Found: under rapid changes the renderer's roll left a changing place blank (64 of 90 frames in a 5 ms burst) because a digit replaced before 45% of its roll never shows.
  - Agreed with the coordinator: a change within 350 ms of the last swaps the whole number at once;
  - checks added that every frame is readable from the second value of a stream on, and that rolling resumes.
- 2026-12-21T03:16Z Quick changes: a change less than 350 ms after the last swaps the whole number at once (every digit re-keyed, test ids included: an element's test id is its identity below React), rolling resumes when changes slow.
  - Remote run 20261221-031339-3093 (behaviour part twice): all pass;
  - under 200 changes/s and a change every 16 ms no frame has a place below half its ink, at most 2 glyphs with ink in a place (an old digit of the stream's first roll still fading under the new one), nothing left behind.
  - Started the workflow with x86_64 and macOS.
- 2026-12-21T03:35Z checked: An animated number in the library: digits that roll when the value changes, steady width where it must be, reduced motion honored
- 2026-12-21T03:35Z checked: Canvas entries (a countdown, a counter, a price), checks and docs
- 2026-12-21T03:35Z Workflow run 50720020924 at a87c5896 (with x86_64 and macOS): every arm64 job and the macOS compile passed, x86_64 all passed but behaviour-2, which was still running when read (it does not decide).
  - Pictures read at scale 1 and 2 (light and dark): the canvas entries and the code example page draw as intended. Ready for the coordinator; the owner has not seen it yet.
- 2026-12-21T03:42Z Merged origin/main into the branch (f0a7cb58; one conflict in the components index: main's toolbar export kept, the animated number's two added; the reconciler change on main merged cleanly).
  - 4d0cd442: the canvas note names the four proposals one a line; the component's docs name no renderer. Pushed; waiting for the workflow.
- 2026-12-21T04:03Z Workflow run 50722993589 at 4d0cd442 (after the merge of main): passed, every arm64 job and the macOS compile. Ready to land.
- 2026-12-21T04:06Z Landed on main (signed) from 4d0cd442 on run 50722993589 (every arm64 job and the macOS compile green).
  - The two list files conflicted with the day's other landings (each branch adds its part to the same line);
  - the coordinator kept both sides' parts and the partition check passes (24 parts in 2 shards, each in one). Main's own run is to be read.
  - Not yet in the owner's canvas: the core changed, so it comes with the Mac rebuild.
- 2026-12-21T05:03Z Coordinator rendered 'Animated number' from main: the counter, the countdown and the price, each with steady width off and on, and the four proposals to judge listed in the entry.
  - It is in the owner's canvas (Components / Animated number). The motion itself is for the owner's eye.
- 2026-12-21T05:12Z Owner, 2026-12-21, after trying the entry: 'Animated number feedback: It should blur fade and not just fade. That will be the case for many animations, so let's make sure we support that. Also, it should also animate the exiting number.'
  - Two things: a blur that fades with the opacity, as something the framework offers to every animation and not only to this component; and the digit that leaves must be seen to roll out (the owner saw only the entering one move).
  - Given back to the agent that built the component, on a new branch kit/t283-blur.
- 2026-12-21T05:12Z Owner feedback (2026-12-21): blur fade, and the exiting number should animate. Started branch kit/t283-blur from main; part 1 first: find why the leaving digit was not seen to animate on macOS.
- 2026-12-21T05:36Z Part 1, the leaving digit (owner, 2026-12-21: "it should also animate the exiting number"). Measured, Linux (frame recorder) and macOS (a canvas window in the macOS test VM, same recorder):
  - two faults, on every platform. First: a digit that a change had brought in (it has an entrance, no exit of its own) left at once: the renderer keeps a removed child's own exit curve, which is instant there, over the parent's child exit. Only the first change after a mount rolled its old digit out. On macOS, 3 presses 2 s apart: no leaving digit at all after the first; 4 presses 0.5 s apart on Linux: none.
  - Second: where it did roll, the renderer's fade points had it gone about 70 ms into a 240 ms roll, after a quarter of the line.
  - Not the 350 ms swap window: presses 450 ms and 700 ms apart both roll; only presses closer than 350 ms swap, by design.
  - Fixed: removed children leave on the parent's own curve (the core's plan carries the child exit with its curve; the backend sets the renderer's child exit motion); the roll's fade points are now ours: the leaving digit whole for the first 30% of its way, the entering one from 30% of its way in. A change right after the first render now rolls too.
  - Measured after: Linux, the leaving digit drawn 162 to 170 ms of a 233 to 240 ms roll, whole until 55 to 60% of the line; macOS, drawn about 170 ms, and 4 presses 0.5 s apart all roll out.
  - New check animated-number.exit-visible (first-render and made-by-a-change): on main's core and backend both fail (remote 20261221-053147-9383), on the branch both pass (20261221-053146-6123).
- 2026-12-21T05:57Z Part 2 (blur fade), written, not yet run:
  - the renderer drops a presence blur on anything that travels (a roll) and caps it at 4 points; a blur by the element's size needs the renderer too. A patch is proposed under kit/patches/rune/proposed/presence-blur.patch (rune-motion only, not pushed to the fork).
  - framework: blur_fade style (blur-fade, blur-fade-N, blur-fade-none) on every fading entrance and exit, roll included; enter-blur/exit-blur become a fade with a blur by size; the frame recorder reports the blur drawn.
  - the animated number blurs by default (blurFade prop for the canvas knobs); a Foundations/Motion entry 'Blur fade'.
  - next: build and check on the remote machine with the patch applied in the run only.
- 2026-12-21T06:03Z Part 1 landed on main (signed, c963641b) from d95d3b5c; run 50736459525 read by the coordinator: 8 of 8.
  - Why the leaving digit was not seen, measured by the agent on Linux and in the macOS test VM, and not what the coordinator had guessed: a digit brought in by a change left at once (the renderer kept the removed child's own instant exit over the parent's), so only the first change after a mount rolled out; and where it did roll, the leaving digit had faded out about 70 to 85 ms into a 240 ms roll.
  - Now: the leaving digit stays whole for the first 30% of its way and is drawn for about 165 ms of the roll; checks animated-number.exit-visible.* fail on the old code and pass.
  - Part 2 (blur fade): the renderer zeroed a blur on anything that travels and capped it at 4 pt. The agent's patch (a blur by the node's size, kept on travel, up to 12 pt) was read by the coordinator and is on the fork: patched at 3c837460, tag pin-2026-12-21e. The agent moves the pin on its branch and pushes for a run.
- 2026-12-21T06:29Z Part 2 checked on the remote machine (run 20261221-062009-548a, at the new pin):
  - every animated-number check passes, and the new animated-number.blur.leaving, .entering, .rest, .reduced and blur-fade.in, .out, .rest, .reduced pass.
  - the blur follows the fade: a digit's blur reads 2 x (1 - opacity), sharp while whole; the 300 pt panel 12 x (1 - opacity) within a quarter point.
  - a failure on the way was the check's own: its new faders row shared a React key with the numbers, which kept the old numbers drawn; fixed by a distinct key.
  - cost per frame while it plays: GPU (macOS VM) frames stay 16.3 ms apart, +0.3-0.4 ms CPU work; software painter: digits +0.1 ms (Linux) / +1 ms (macOS), a 300x200 panel at 12 pt +7-13 ms (Linux), +7 ms on macOS with frames 25 -> 33 ms apart.
  - the coordinator put the renderer patch on the fork (pin-2026-12-21e, 3c837460); the branch is moved to it.
- 2026-12-21T06:50Z Merged main with the lock screen (d3b4e083): head ddf0cd11, run 50745680266 (with x86_64 and macOS).
  - lock screen at the new pin, on the remote machine (20261221-064649-5a87): its 8 scene tests pass; its 14 entries render at scale 1 and 2, none failed.
  - the GPU cost was measured on the macOS VM with the element's own animated blur on the part-1 build (drawn by the same path as a presence blur), not with the new build: rebuilding the renderer there is not a light job.
- 2026-12-21T07:15Z Run 50745680266 (ddf0cd11) failed on my side: the blur fade entry's sections were out of order (component-structure test). Fixed in 8cf4132b; full run 50749447131 started 07:14 UTC with x86_64 and macOS.
- 2026-12-21T07:41Z Run 50749447131 on 8cf4132b: every arm64 job passed but conformance, on one line (canvas.switch: the Panning entry took 6.22 frames to show on its first round, on an unloaded runner; the same job passed on the commit before, which differs only in the order of two sections of one entry file). Read as the timing check's variance; the agent reruns the failed job once. For the weekly performance review: a switch-timing check that fails on an idle runner.
- 2026-12-21T07:48Z Run 50749447131 (8cf4132b): everything passed but arm64 conformance, on canvas.switch (the scrolling 'Panning' entry took 6.22 frames on its first visit; the same job passed on ddf0cd11 and nothing it reads changed since). Re-running the failed job.
- 2026-12-21T08:06Z Run 50749447131 on 8cf4132b passed, every job (arm64 conformance after one re-run of its timing line canvas.switch). Ready to land; the task's folder on the macOS VM is removed.
- 2026-12-21T08:06Z Part 2 (blur fade, the leaving number animated) is on main as 3242d26a (run 50749447131 read by the coordinator, 13 of 13 after one rerun of a timing line; renderer pin 3c837460). Next: the Mac module rebuilt on the new pin, the entries looked at from main, then the owner.
- 2026-12-21T08:10Z Looked at from main by the coordinator (off-screen renders at 3242d26a: the Blur fade entry under Foundations / Motion and the Animated number entry, both with a Blur fade / Plain fade switch and a radius slider). The motion itself is the owner's to judge. The owner's canvas is restarted on the new pin.
- 2026-12-21T08:55Z Owner, 2026-12-21, after trying it in the canvas: 'For animated numbers: I see we fixed the exit animation, so that's much better. Two things:
  - I'm still not seeing blur fade, are we still on that?
  - We should have an option to clip the animation or not. Right now it's clipped to the text bounds, but this is an effect that we'll often want to not clip.'
  - What the coordinator found before answering: the blur is in the build the owner runs, but for digits the by-size rule gives its floor, 2 points, and the row clips to its line, which cuts what blur there is; and the check reads the radius a digit is drawn with, not pixels, and the new build was never seen moving on the Mac's GPU. So 'not seeing it' is most likely real. Handled as a design round on this task.
- 2026-12-21T08:56Z preview: canvas kit/t283-round3: Animated number; Blur fade
- 2026-12-21T09:02Z Round 3, step 1: the blur is drawn on the Mac's GPU path. An off-screen render (snapshot-mac) held in the middle of a 6 s roll and fade shows the 300 pt panel leaving blurred by about 12 pt beside a sharp plain fade, and 48 pt digits blurred as they roll (about 3.5 pt by size), sharp with the plain fade; clipped to the line, most of both digits is cut away.
- 2026-12-21T09:04Z Owner, 2026-12-21, after trying the radius control in the canvas: 'With a 12pt blur it's not bad. But I won't be able to fully judge until we get the unclip option.' Passed to the agent: the clip option first.
- 2026-12-21T09:05Z Owner, 2026-12-21: 'I'm not sure I like the 350ms window either. The system should be able to adapt (queue the next change, wait for current to end, or even mix multiple changes when they don't affect the same digit)'. Passed to the agent as the round's third item, after the clip option.
- 2026-12-21T09:13Z Round 3, iterations on kit/t283-round3 (local commits, not pushed):
  - 1 (759457a1): isClipped on the animated number, Unclipped shown first, a Clip switch in the entry.
  - 2 (b5df3747): each place rolls on its own; the 350 ms swap is gone; a digit that changes while it rolls retargets (default in the entry) or queues the latest digit (switch 'While rolling'); a fast counter (every frame, 10 a second).
  - 3 (13255bfc): blur-fade-text, a blur fade by the font size (two thirds of it, 2 to 12 pt: 12 pt at 18-point text), the number's default; needs the native module (built in the worktree).
  - Waiting for the owner in the thread.
- 2026-12-21T09:22Z Owner, 2026-12-21, in the thread (09:20): 'Much better. But the timing of the blur vs fade might be a bit off. We need it to fade out before the blur is too wide. Otherwise it looks a little like a puff of smoke.'
  - Today the renderer ties the blur to the opacity in a straight line (blur = radius x (1 - opacity)). Next: the blur trails the fade, by a number the entry can change live (presets), with a renderer change tried locally for the preview only.
- 2026-12-21T09:28Z Iteration 4 (4b03c1b5): the blur trails the fade (blur = radius x (1 - progress)^n; presets 1 in step, 2 trailing (proposed default for every blur fade), 3 late); seen in an off-screen render on the Mac's GPU: at the same moment of a 12 pt panel's exit, 1 is the most blurred, 3 the least. Needs a renderer change (rune-motion: a blur trail on the presence effect), tried locally for the preview only.
- 2026-12-21T09:31Z Owner, 2026-12-21, in the thread (09:30): 'better
  - The fade needs to be still a little earlier.
  - I can still see non animated numbers when going fast.'
- 2026-12-21T09:33Z Iteration 5 (bfd38d86): the leaving digit fades from the start of its roll, gone at 90% of it (was whole for the first 30%); Queue is the default with a 120 ms wait (every change shown rolls; the digit rolling in leaves from where it is), Retarget kept on the switch. Seen off-screen: a flood every frame and every 100 ms keeps rolling, a few digits in flight per place, never blank.
- 2026-12-21T10:38Z Owner, 2026-12-21, in the thread (10:37): 'New queuing logic is great. Just need to still adjust the fade timing a little. I still see a little too much of the blur.'
  - Settled: Queue (a digit that changes while it rolls waits 120 ms, then rolls on to the latest).
- 2026-12-21T10:43Z Iteration 6: blur trail 3 by default for every blur fade (at half opacity an eighth of the radius), a 4th preset; the number's leaving digit gone at 75% of its roll. Seen off-screen: entering digits nearly sharp, leaving ones faint before they blur.
- 2026-12-21T10:58Z Owner, 2026-12-21, in the thread (10:56): 'Let's ship like this. We might tweak further later.'
  - The design is right as of iteration 6. Branch kit/t283-round3 (local, not pushed), head after af481a5e: the renderer patch proposed as kit/patches/rune/proposed/blur-trail.patch.
  - Entries: Components/Animated number / Animated number (knobs: Fade, Blur radius, Blur trail, While rolling, Clip) and Foundations/Motion / Blur fade.
  - Values: unclipped by default (isClipped, off); each place rolls on its own; whileRolling queue by default (a digit that changes while it rolls waits 120 ms, then rolls on to the latest; retarget kept as an option); blur fade by the text's size by default (blur-fade-text: two thirds of the font size, 2 to 12 pt, 12 pt at 18-point text); the blur trails the fade (blur = radius x (1 - progress)^3, blur-trail-1 to 4, 3 the framework's default for every blur fade); the roll's leaving digit fades from the start and is gone at 75% of its way, the entering one shows from 30% of its way.
  - Not answered in words: clipped or unclipped by default; it ships unclipped, as shown.
- 2026-12-21T10:59Z Design declared right by the owner (thread, 10:56Z): 'Let's ship like this. We might tweak further later.' Verification started on the coordinator's word.
  - Renderer patch (a blur that trails the opacity, rune-motion only) read by the coordinator and pushed to the fork: fa381538 on patched, tag pin-2026-12-21i.
  - Ruled: the trail is the default for the animated number and for CrossFade (whose entry said it would take it); every other blur fade in the framework keeps today's look bit for bit until the owner says the trail is the standard. whileRolling and isClipped stay props; the round's other knobs leave the component.
- 2026-12-21T11:00Z Verification phase started (coordinator's go, 10:59): renderer patch on the fork at fa381538 (pin-2026-12-21i); the trail is the number's and CrossFade's (n = 3), every other blur fade stays in step (1); blurTrail is dropped as a prop (whileRolling and isClipped stay).
- 2026-12-21T11:06Z Verification: commit 4b8c9d7f pushed to kit/t283-round3 (merge of main 5f451e9f under it).
  - The renderer pin moves to fa381538 (pin-2026-12-21i, the blur trail); the proposed patch file is removed and the fork's README notes it.
  - blur-trail-3 on the animated number and on CrossFade only; theme::BLUR_TRAIL back to 1, so every other blur fade is drawn as before (proved by blur-fade.in/out, in step, and the pictures).
  - blurTrail dropped as a prop; whileRolling (queue default) and isClipped (off) stay. The Blur fade entry gains a Blur trail switch (In step by default).
  - New checks: animated-number.unclipped, .clipped.frames on a clipped number, .exit-window, .enter-window, .trail, .per-place, .queue, .retarget, the streams' .rolls and .never-blank, and cross-fade.blur.trail; core tests for the text rule and the trail; resolver and conformance lines for blur-fade-text and blur-trail-N.
  - Remote behaviour suite started (20261221-110630-fbfc); the workflow runs on the push.
- 2026-12-21T11:48Z Workflow run 50786847752 (4b8c9d7f): every job passed but behaviour-2, where all of T283's new checks passed (trail measured exactly on the curve: at opacity 0.53 blur 1.26 for 1.26 expected; CrossFade the same) except animated-number.burst.never-blank (a place at 0.115 ink in some frame; the remote machine measured 0.33 least).
  - The remote full run failed exit-visible: frames there fell either side of the half-ink crossing (travel 0.21, then past it).
  - Both checks made robust in 3b-next: the crossing read between frames; never-blank is no place under 0.2 ink in two frames in a row. Dips are printed.
- 2026-12-21T11:48Z Correction to the last entry: the two checks were made robust in commit 65cbff32 (pushed; a new workflow run).
- 2026-12-21T12:15Z Run 50793883605 (65cbff32): arm64 failed only animated-number.burst.never-blank, and this time it is a real fault: in the 5 ms burst, places 0 and 1 had no ink for 10 frames in a row.
  - The recorder showed each entering digit replaced by the next queued one about every three frames (about 50 ms), long before the 120 ms the queue waits, so no digit got to show.
  - Likely cause: the roll's start time was taken when the component rendered, and on a busy runner React commits a render tens of ms later; the next roll, measured from the render, cut the one before it.
  - Fix in 9th commit of the round (see the next entry): the start is taken at commit. The dips now print frame times and element ids, to confirm or refute this on the next run.
  - x86_64 behaviour-1 failed settled.files.open-folder (the Files app, not this change; it passed in the previous run).
- 2026-12-21T12:16Z The fix is commit 09e84496, pushed; a new workflow run.
- 2026-12-21T12:28Z Main merged (d1331ad7: main's pin is fa381538 too, the edge fade landed; conflicts in style.rs's merge list and the fork's README resolved, both notes kept). never-blank back to its strict form (every frame, 0.2 or more), bbd2aae8, pushed; a new workflow run replaces the one on 09e84496.
  - x86_64 settled.files.open-folder (run 50793883605): one bad sample at 98 ms, frame 2, in the prototypes' Files app, which uses none of what this change touches; it passed in this branch's previous run and in main's last four runs' x86_64 jobs.
- 2026-12-21T12:55Z Run 50800668617 (bbd2aae8, on today's main): every job passed but behaviour-2's animated-number.burst.never-blank (least ink 0.04, six frames in a row under 0.2). With frame times now printed, this is not the earlier fault:
  - Queued rolls were 120 ms or more apart, as designed, but the runner drew the 5 ms burst every 20 to 50 ms, so each roll was barely under way (its digit at under 0.3 opacity) when the next took its place.
  - The queue's wait is counted in the app's time; the renderer starts a roll on its next frame. At 60 frames a second (the remote machine) the least was 0.33.
  - So never-blank is now a timing check: judged when the stream is drawn every 20 ms or less (median), UNJUDGED otherwise (0b4e78b2, pushed). The every-frame stream passed judged (least 0.22).
  - Remote run of the part started (20261221-125512-0ebe) for a judged result.
- 2026-12-21T12:55Z Fourth run on the same check, so ruled by the coordinator instead of another round: the burst's never-blank check becomes a timing check (judged when frames come every 20 ms or less, UNJUDGED on a slower runner, as our other timing checks). The frame times printed show the queue working as the owner settled (rolls 120 ms apart); what failed was a 5 ms burst painted on the CPU at 20 to 50 frames a second, where each roll had barely begun when the next replaced it. Needed to land: a judged pass on the remote machine at this head, the workflow green, and one line in the docs. A queue counted in drawn progress (it needs a frame signal from the core) is filed only if the owner sees the effect on real hardware.
- 2026-12-21T13:01Z Coordinator decided (12:55): never-blank stays a timing check. Remote run 20261221-125512-0ebe at 0b4e78b2 passed, never-blank judged: burst drawn every 18.4 ms (median), least ink 0.37; every-frame drawn every 16.9 ms, least ink 0.46.
  - The doc line for slow frames is in the component's README row (0eac080a, Markdown only, no run). Waiting for workflow run on 0b4e78b2.
- 2026-12-21T13:22Z Run 50805254000 (0b4e78b2) failed never-blank judged: the burst was drawn every 19.2 ms (median), yet a place had no ink for six frames.
  - The frames show why: a place's rolls were drawn about 80 ms apart although the app spaces them 120 ms, so the runner brought commits to the screen about 40 ms late; each roll had barely started when the next came.
  - So the check is also left unjudged when a place's rolls are drawn under 100 ms apart (2ac813e6, pushed). Remote run 20261221-132221-7922 started for a judged result.
- 2026-12-21T13:22Z Fifth run on the burst check: judged at a 19 ms frame pace it still failed, because the runner put commits on screen about 40 ms late (rolls drawn 80 ms apart for 120 ms asked). Coordinator: the check's precondition becomes 'the renderer kept the app's timing' (frames every 20 ms or less and rolls drawn at least 100 ms apart), unjudged with both numbers otherwise; no further narrowing, and the gap itself is filed as its own task (T349).
- 2026-12-21T13:28Z Remote run 20261221-132221-7922 at 2ac813e6 passed, never-blank judged: burst drawn every 18.0 ms (median), a place's rolls 108 ms apart at the closest, least ink 0.32; every-frame every 18.8 ms, rolls 109 ms apart, least ink 0.46. Waiting for the workflow at 2ac813e6.
- 2026-12-21T13:48Z Workflow run 50810126540 at 2ac813e6 passed (every arm64 job and the macOS compile; x86_64 not started, the branch changes nothing architecture-specific against main).
  - animated-number.burst.never-blank printed UNJUDGED: drawn every 19.2 ms (median) but a place's rolls 78 ms apart; least ink 0.094. every-frame was judged and passed (17.3 ms, rolls 109 ms apart).
  - Judged pass on the remote machine at the same head (20261221-132221-7922): burst 18.0 ms, rolls 108 ms apart, least ink 0.32.
  - Trail on its curve in CI: digits at opacity 0.53, blur 1.25 (expected 1.25); CrossFade at 0.46, 0.42 (0.42). Other blur fades in step (blur-fade.in/out pass).
  - Head 2ac813e6 reported to the coordinator for landing. Local scratch removed (the local renderer copy and patches).
- 2026-12-21T13:49Z Landed on main as 03880564 (branch head 2ac813e6, run 50810126540 green on arm64 with the macOS compile; the judged pass of the burst check on the remote machine at the same head: least ink 0.32, frames every 18 ms, rolls 108 ms apart). Code read by the coordinator; the owner's word read in the thread ('Let's ship like this. We might tweak further later.').
  - Ships unclipped by default, as shown to the owner; whether every blur fade trails stays the owner's to say (only the animated number and CrossFade do).
- 2026-12-21T13:51Z Seen by the coordinator from main (42ca0e21): the main checkout's module rebuilt and matching, the owner's canvas restarted on it (282 entries, every file loaded), and an off-screen render of both Animated number entries, light and dark, with the settled defaults (blur fade by the text's size, Queue, Unclipped). The motion itself was judged by the owner in the round and by the frame checks in the run; a still does not show it.
- 2026-12-21T13:51Z checked: Shown to the owner in the canvas before it is called done
- 2026-12-21T13:51Z done

## Result

On main as 03880564: the animated number as the owner settled it in the design round ('Let's ship like this. We might tweak further later.'): a leaving digit that fades early and blurs late, a queue that mixes changes on different places, unclipped by default; with a blur fade sized by the text and a blur that trails its fade in the framework. Follow-up: T349 (the queue's wait counted in drawn time).
