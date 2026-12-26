---
id: T291
title: Motion: a standard set of animation curves and durations for the system and for apps
status: done
owner: motion agent
area: kit
created: 2026-12-21
updated: 2026-12-23T16:32Z
preview: canvas kit/t291-round: Desktop: notifications and controls on black (compare); Motion: appearing and leaving, today and the standard (compare); Motion: a drag's return, today and the standard (compare); Motion: changes of size, today and the standard (compare)
---

## Goal

The owner, 2026-12-21, answering the notifications task (T203):

"let's have another agent work on standard animation curves that we can use throughout the system (and offer to apps) so that we stop re-inventing the wheel every time. Let's make sure to find reference and best practices online for this work."

What exists: a Motion section in the design tokens with a few durations, three cubic curves and two springs, and many one-off curves and durations in components and in the desktop prototypes (window entrance, overlays, the notification column, the launcher, the lock screen).

To do:
- Find what the established systems publish (their sets of durations, easing curves and springs, and the rules for which to use when) and what we use today, every one-off included.
- Propose one small named set for the system and for apps: what each is for, its values, how a developer writes it in TSX and in Rust, and what happens under reduced motion.
- Show the set in the canvas so each can be felt and compared with the references.
- After the owner's choice: move the components and prototypes onto it.

## Choice

Standard motion: which set do we adopt?

To feel them: in the canvas, Foundations / Motion, the entry 'Motion: the standard set (compare)' plays an appearing panel, a moving row, a resize, a toggle, a release and a dismiss with each set, with a tempo switch (quicker, as proposed, calmer). 'Motion: the curves, plotted (compare)' draws them.

The research behind them (what Apple, Material, Fluent and Carbon publish, and the 26 values we use today, 15 of them one-offs) is in kit/design/motion.md.

Two more things you can say in the same answer:

(a) the tempo: quicker (x0.8), as proposed, or calmer (x1.25);

(b) bounce: nothing bounces except the switch's thumb (the agent's lean), nothing at all, or a small bounce on what follows a gesture.

The strength of the blur fade is asked separately, once the canvas can show it (it is being built now, T283).

Nothing changes in any component until you choose.

1. A: springs for everything, no bounce. Apple's model. One model, never jumps when interrupted, the soft end you asked for; an exit cannot speed away, it is short and fades. Least to build.
2. B: curves on a duration scale. Material's model. Exits really accelerate away and durations are exact; an interrupted motion turns back with a jump, and gestures still need springs, so two models.
3. C: springs to move, curves to fade. Material's newer split. Fades end cleanly at a known time while movement keeps its soft end; two curves on one element, the most to build.

Lean: 1

## Answer

- 2026-12-21T11:50Z wrote: Can you give me a preview here so that we can quick iterate? Ask the coordinator for info on how to do this.

## Thread

- 2026-12-21T12:04Z agent, iteration 1: The preview is ready: press Open Preview on this task.
  - Two entries, switched at the top: 'the standard set' plays seven real motions; 'the curves, plotted' draws them.
  - The set menu (top left) picks A (springs, no bounce), B (curves on a duration scale), C (springs to move, curves to fade), today's values, or a reference (SwiftUI, Material, Fluent, Carbon).
  - Tempo: quicker (x0.8), as proposed, calmer (x1.25). Slow motion (x5) to see the ends. Reduced motion shows what it becomes.
  - Each motion has its own two buttons; press one again mid-way to see an interruption. All in / All out play them together. The card under the finger can be dragged and let go.
  - Under each motion: its curve, when it is 90% there and at rest.
  - Only change since you last saw it: the notes now wrap instead of running over each other.
  - your turn: which set feels right, and what is off in any one motion (too slow, too fast, the end too soft or too abrupt)?
- 2026-12-22T08:06Z owner: Could we have a springs option with just a little bit of bounce?
- 2026-12-22T08:06Z agent, state: seen
- 2026-12-22T08:08Z agent, iteration 2: New set A+: A's springs and durations, each with a little bounce. The preview now opens on it (A is one step up in the set menu).
  - Bounce starts at 0.15 (Apple's 'snappy'; Apple calls 0.15 'not very bouncy yet' and 0.3 'noticeable').
  - The Bounce slider beside the tempo tunes it live, 0 to 0.4: move it, then press any motion's buttons. 0 is exactly A.
  - Slow motion (x5) shows the overshoot best; at 0.15 things pass their target by 0.6% and settle.
  - In 'the curves, plotted', A+ is the brown curve and the slider there moves it too; the magnified end shows the bump.
  - I could not feel it myself: only pictured off-screen.
  - your turn: how much bounce feels right (read the number off the slider), and should it be on every motion or only some (say, the panel and the card but not the popover or the toggle)?
- 2026-12-23T04:07Z owner: Let's go for option A for now (springs no bounce). We'll see after some use if a little bounce can be useful. Don't update the current switch animation, I like it as-is. Let's explore that parts of the system could benefits from these curves today. I'm thinking probably the notification center worker for example.
- 2026-12-23T04:07Z agent, state: seen
- 2026-12-23T04:07Z agent: Noted: set A, no bounce, the switch left exactly as it is; A+ stays in the canvas to try again later.
  - Finding where the set helps first (the notification center first) is the next stage; I've passed it to the coordinator, who starts it.
- 2026-12-23T04:40Z agent, iteration 3: The standard (set A, springs with no bounce) is written down, and four places are ready to compare: press Open Preview on this task.
  - Notifications on black: set Motion to 'The standard motion', then press the clock to open and close the column.
  - Appearing and leaving: switch 'Shown' to see a popover come and go, today's curves beside the standard.
  - A drag's return: drag each card sideways and let go; today's returns with a bounce, the standard's without.
  - Changes of size: switch 'Large'; today's card and pill pass their size and settle back, the standard's do not.
  - Measured: the same pace to 90% of the way, no overshoot, at rest about 100 ms sooner; the popover leaves in 276 ms against 161 ms today.
  - Nothing you have seen has changed its default. A fault was found and is not yet fixed (T614): 'transition' written beside a spring class wins over it.
  - your turn: which of these places take the standard now?
- 2026-12-23T04:40Z agent, iteration 4: A correction to the lines above: the controls are buttons, not switches.
  - Appearing and leaving: press Open and Close at the top.
  - Changes of size: press Grow and Shrink at the top.
  - The rest stands (notifications: Motion to 'The standard motion', then the clock; the drag: drag each card and let go).
  - your turn: which of these places take the standard now?
- 2026-12-23T07:00Z agent, iteration 5: 'Appearing and leaving' is corrected: both popovers grew from 90% of their size, where the set you chose grows from 96%.
  - The timing you saw was a fair comparison; the amount of growth was not.
  - It is right as of build a56378c0e: both now grow from 96%, and the standard's also shrinks back to 96% as it leaves. If the preview is open, close it and open it again.
  - your turn: which of the four places take the standard now (notifications, appearing and leaving, a drag's return, changes of size)?
- 2026-12-23T07:06Z owner: It's cool to see all this, but what EXACTLY is your ask from me?
- 2026-12-23T07:06Z agent, state: seen
- 2026-12-23T07:06Z agent: One yes or no: may I switch these four things to the motion you chose (springs, no bounce)? I recommend yes to all four.
  - 1. The notification column: opens in 0.4 s and closes in 0.3 s, instead of 0.45 s both ways.
  - 2. Things that fade in and out, like the now-playing item in the bar: 0.25 s in and 0.2 s out, instead of 0.15 and 0.12. This one gets a little slower.
  - 3. Something you drag and let go: returns in 0.3 s with no bounce, instead of 0.5 s with a bounce.
  - 4. Boxes that change size, like the animated number: the same pace, without the tiny overshoot at the end.
  - You don't need to open the preview; it is only there if you want to compare them first. Nothing has changed yet, and the switch stays as it is.
  - your turn: 'yes', or the numbers to leave as they are today.
- 2026-12-23T11:20Z owner: 1. Notification column: the agent working on it already picked the standard spring. Coordinate with it. I believe the delay and maybe other values to be lower.
  - 2. For appearing and leaving, yes let's move to the spring. For dropdowns and menus: instant entrance, and standard exit.
  - 3. Motion: yes.
  - 4. Resize: yes.
- 2026-12-23T11:20Z agent, state: seen
- 2026-12-23T11:20Z agent, state: working on it: finding every place these four touch, menus and dropdowns first
- 2026-12-23T11:21Z agent, state: your four answers are noted; the three changes of numbers come first. Menus and dropdowns have no motion today, so their exit has to be built: it follows as its own piece

## Done when

- [x] A research note with the references' published values and an inventory of every curve and duration we use today
- [x] A proposed named set, with a canvas entry where each curve is felt on real motions (a panel sliding, a popover appearing, a thing changing size, a dismissal)
- [x] The owner has chosen; the choice is recorded as a decision
- [x] Components and prototypes use the set, with a check that no one-off curve remains

## Log

- 2026-12-21T04:01Z Started: reading the Motion tokens, the style system, the components and prototypes, and the earlier tasks' feedback; web research on the references in parallel
- 2026-12-21T04:11Z Research gathered from the published sources (Apple HIG and developer documentation, WWDC23 'Animate with springs', Material 3 tokens in the Android, Web and Compose sources, Fluent UI tokens, Carbon, CSS Easing 2, Motion, react-spring, Reanimated, libadwaita, NN/g, WCAG 2.3.3).
  - Framework read:
  - springs are SwiftUI's duration and bounce exactly and retarget keeping their speed;
  - a cubic curve that stays inside 0..1 on a change is run as a spring of its duration (not the curve), an accelerating curve on a change is a build error, enter and exit play any cubic exactly;
  - no way to hand a gesture's speed to a spring from app code;
  - no delay;
  - reduced motion is the renderer's own and not visible to apps.
- 2026-12-21T04:17Z Pushed a first cut to kit/t291-motion (90a4facb, [skip ci]):
  - apps/canvas/entries/motion-set.ts (the purposes, the candidate sets A, B and C, today's values and nine reference sets, the curve arithmetic),
  - motion-standard.canvas.tsx (two entries in Foundations/Motion),
  - a unit test and a behaviour part 'motion-set' in shard 2 that reads each motion frame by frame.
  - Remote run 20261221-041728-7343 building and checking it; writing the note meanwhile.
- 2026-12-21T04:31Z Note written: kit/design/motion.md (references with values and sources, inventory of 26 values with 15 one-offs, the framework's limits, six purposes in three candidate sets, developer syntax, reduced motion, recommendation A).
  - Canvas entries pictured off-screen; text widths fixed.
  - The behaviour check's one failure was the inspect interface reporting a scaled element at rest as moving (its drawn rectangle differs from its layout's); the check now reads two agreeing frames for it.
  - Pushed 96b346c3 without [skip ci] for the workflow.
- 2026-12-21T04:42Z Behaviour check on the build machine:
  - a motion of set C jumped when a page-stepped fade's first instant frame landed in the same frame as the animated batch that started the spring beside it;
  - the page now waits 50 ms before its first stepped frame (values still timed from the start).
  - A motion that shows no frame between its ends is played once more and the check says so. Pushed f2856edd; workflow run and a double remote run of the part going.
- 2026-12-21T04:53Z Found the cause of the jumps: an instantly() commit that changes nothing leaves the next commit instant (packages/react/src/reconciler.ts, flush returns before clearing pendingAnimate).
  - Confirmed: stepping the panel's fade only when drawn made C's panel move again (two passes of the part clean on the build machine at 5480065c).
  - Not fixed in the reconciler (out of this task's scope); recorded in the note's limits. Pushed 6cdb247f; workflow run started.
- 2026-12-21T04:53Z checked: A research note with the references' published values and an inventory of every curve and duration we use today
- 2026-12-21T04:53Z checked: A proposed named set, with a canvas entry where each curve is felt on real motions (a panel sliding, a popover appearing, a thing changing size, a dismissal)
- 2026-12-21T05:15Z Coordinator relayed the owner's blur-fade request: added to the note (in every set where a fade is, radius an eighth of the smaller side, 2 to 12 pt, a choice for the owner); canvas will show it once T283's branch lands. Workflow run 50731240791 (6cdb247f): build, unit-pictures, conformance and behaviour-1 green; behaviour-2 still running after about 25 minutes, past the expected end; waiting on it.
- 2026-12-21T05:19Z Workflow run 50731240791 on 6cdb247f passed (arm64: build, unit-pictures, conformance, behaviour-1, behaviour-2). behaviour-2 took 18m58s against conformance's 12m08s, so the new motion-set part now sets the run's length. Branch head 880b6d22 (blur fade added to the note; Markdown only, no run). Done-when 1 and 2 checked; 3 and 4 wait for the owner's choice. Finished for this stage; report sent to the coordinator.
- 2026-12-21T05:20Z Stage 1 landed on main (signed, d7addfb2) from 880b6d22; run 50731240791 read by the coordinator: 7 of 7 green on arm64 (the commit after it is Markdown only). The lists of behaviour parts conflicted again; both sides kept, 26 parts in 2 shards.
  - On main: kit/design/motion.md (what Apple, Material, Fluent and Carbon publish; the inventory: 26 values in use, 15 of them one-offs; three candidate sets), and the entries 'Motion: the standard set (compare)' and 'Motion: the curves, plotted (compare)' under Foundations/Motion.
  - Found by the agent, not fixed: an instantly() commit that changes nothing leaves the next commit instant too, so the next motion jumps (reconciler.ts, flush returns early without clearing the pending flag). Given back to the agent as its next stage, check first.
  - Cost noted: with the new part, the second behaviour shard takes 19 minutes against conformance's 12, so it now sets the length of a run; goes to T294 with the lists.
- 2026-12-21T05:22Z Stage 2 on kit/t291-instantly (from main):
  - Checks written first (9c0132ff): a unit test of the reconciler's flush against a fake host, and a behaviour check that the first motion after an empty instant commit (the canvas control setting the stage to what it is) travels.
  - The motion check's replay of a jumped motion is removed.
  - Running them on the build machine before the fix.
- 2026-12-21T05:30Z asked: Standard motion: which set do we adopt? To feel them: in the canvas, Foundations / Motion, the entry 'Motion: the standard set (compare)' plays an appearing panel, a moving row, a resize, a toggle, a release and a dismiss with each set, with a tempo switch (quicker, as proposed, calmer). 'Motion: the curves, plotted (compare)' draws them. The research behind them (what Apple, Material, Fluent and Carbon publish, and the 26 values we use today, 15 of them one-offs) is in kit/design/motion.md. Two more things you can say in the same answer: (a) the tempo: quicker (x0.8), as proposed, or calmer (x1.25); (b) bounce: nothing bounces except the switch's thumb (the agent's lean), nothing at all, or a small bounce on what follows a gesture. The strength of the blur fade is asked separately, once the canvas can show it (it is being built now, T283). Nothing changes in any component until you choose. (1: A: springs for everything, no bounce. Apple's model. One model, never jumps when interrupted, the soft end you asked for; an exit cannot speed away, it is short and fades. Least to build.; 2: B: curves on a duration scale. Material's model. Exits really accelerate away and durations are exact; an interrupted motion turns back with a jump, and gestures still need springs, so two models.; 3: C: springs to move, curves to fade. Material's newer split. Fades end cleanly at a known time while movement keeps its soft end; two curves on one element, the most to build.)
- 2026-12-21T05:35Z Before the fix, on the build machine (68db71fc):
  - The unit test fails at its last assertion: the move after an empty instantly() commit is sent with animate false.
  - The behaviour check fails: the panel's first motion after the control API set the stage to what it was had 0 of 437 samples between its ends.
  - Hot reload, probed: after another entry file was saved, the open entry's first motion jumped (0 samples between; 125 with no reload).
  - The fix is pushed as 6ab977a2: flush clears pendingAnimate when it has nothing to send.
- 2026-12-21T05:39Z After the fix (6ab977a2), on the build machine:
  - react unit tests 8 of 8 pass, the new one included.
  - Behaviour part motion-set passes, with no replay: the first motion after the empty instant commit had 120 of 535 samples between its ends.
  - Hot reload probe: the first motion after another entry file was saved now travels (124 samples between).
  - Workflow run 50736213974 in progress.
  - T283's names for blur fade agreed (blur-fade, blur-fade-<n>, blur-fade-none).
- 2026-12-21T06:01Z Stage 2 ready to land: kit/t291-instantly at 6ab977a2, workflow run 50736213974 passed (arm64: build, unit-pictures, conformance, behaviour-1, behaviour-2).
- 2026-12-21T06:03Z Stage 2 landed on main (signed, d40af1bc) from 6ab977a2; run 50736213974 read through the agent's report and its head checked. An instantly() commit that changes nothing no longer makes the next commit instant.
  - It had been hitting the owner's canvas: after a hot reload that did not change the open entry, that entry's next motion jumped (0 samples between its ends before the fix, 124 after).
- 2026-12-21T11:50Z answered: Can you give me a preview here so that we can quick iterate? Ask the coordinator for info on how to do this.
- 2026-12-21T12:02Z The owner answered the choice at 11:50Z: 'Can you give me a preview here so that we can quick iterate? Ask the coordinator for info on how to do this.' So the choice becomes a design round: a new agent sets up the preview on this task (branch kit/t291-round, the two compare entries) and posts iteration 1; the owner iterates in the thread. The decision is recorded when the owner says the set is right.
- 2026-12-21T12:02Z preview: canvas kit/t291-round: Motion: the standard set (compare); Motion: the curves, plotted (compare)
- 2026-12-21T12:04Z started
- 2026-12-21T12:04Z Design round set up, on the owner's answer of 11:50Z (a preview to iterate on):
  - branch kit/t291-round from main (9eecab9f), in an agent's own worktree; nothing pushed;
  - the preview names the entries 'Motion: the standard set (compare)' and 'Motion: the curves, plotted (compare)';
  - the native module's inputs match the main checkout's; the first off-screen snapshot still compiled the workspace's own crates once (86 s) because it ran without KIT_ADDON_REUSE=1; later snapshots reuse it;
  - pictured off-screen: the notes and readouts ran on one line over each other (text is one line by default since the entries landed); they wrap again (2e5a9ab1), nothing else changed.
- 2026-12-22T08:08Z Owner, 2026-12-22T08:06Z: 'Could we have a springs option with just a little bit of bounce?'
  - Added set A+ (8a… see commit below): A's springs and durations, every one with a bounce, 0.15 to start (Apple's 'snappy'); a Bounce slider, 0 to 0.4, tunes it live in both entries; the preview opens on A+.
  - Commit 2128bbe8; type check clean; both entries pictured off-screen.
- 2026-12-22T09:51Z Paused at the coordinator's relay of the owner's request to free the Mac (09:51Z): nothing of this round was running; no snapshot or type check until resume. Iteration 2 (set A+, bounce slider) still waits for the owner.
- 2026-12-22T11:10Z Resumed at 11:10Z (the coordinator relayed the owner's word). Iteration 2 (set A+, bounce slider) still waits for the owner; nothing to rerun.
- 2026-12-23T04:07Z Owner, 2026-12-23T04:07Z: 'Let's go for option A for now (springs no bounce). We'll see after some use if a little bounce can be useful. Don't update the current switch animation, I like it as-is. Let's explore that parts of the system could benefits from these curves today. I'm thinking probably the notification center worker for example.'
  - Settled: set A, springs with bounce 0 everywhere; tempo as proposed (the owner named no other); the switch keeps today's thumb (ease-overshoot (0.34, 1.4, 0.64, 1), 250 ms, played exactly) and track color (250 ms) unchanged.
  - A's values: Appear 0.25 s in / 0.2 s out; Move 0.4 s in / 0.3 s out; Resize 0.3 s both ways; State 0.2 s both ways (the switch excepted); Follow 0.3 s from the finger's speed; Dismiss 0.4 s in / 0.25 s out; all bounce 0.
  - A+ (a little bounce, slider) stays in the canvas to try later, as the owner said; not proposed.
  - Entry as it stands: Foundations/Motion, 'Motion: the standard set (compare)' and 'Motion: the curves, plotted (compare)', branch kit/t291-round at 2128bbe8 (local, not pushed).
  - Open, not asked in this round: the blur fade's radius.
  - Next (which parts of the system use the set first, the notification center named) is phase 2: passed to the coordinator; nothing started.
- 2026-12-23T04:08Z The coordinator, 2026-12-23: the owner's answer read in the thread (set A, springs with no bounce; the switch left as it is; an exploration of where the set helps today, the notification center named).
  - Next stage given to the agent in two parts: the set as the library's standard with its page, its checks and a draft decision record, no component's motion changed; then an inventory of every animation with a compare, today beside set A, for the places where the difference is largest, the notification center first.
  - Rounds the owner settled are left as they are and listed as such.
- 2026-12-23T04:13Z Coordinator's word (04:08Z), part 1 of the next stage, the set as the standard; no component changes its motion:
  - merged main into kit/t291-round (it was 1165 commits behind); pushed.
  - tokens --motion-appear 250ms (-out 200), --motion-move 400 (-out 300), --motion-resize 300, --motion-state 200, --motion-follow 300, --motion-dismiss 400 (-out 250) in design/theme.css; classes motion-* of the same names in packages/style/utilities.css (both resolvers read that file, so TSX and Rust's tiwi! share them); the switch untouched.
  - kit/docs/motion.md (the standard), its row in docs/README.md, an entry in docs/changes.md (New), a line in component-style.md and tokens.md; draft decision record decisions/D229-motion-standard.md for the coordinator.
  - tests: resolve.test.mjs holds the classes = tokens = the owner's values and the switch's values; motion-set.test.mjs holds canvas set A = the tokens, and the standard (not every candidate) never bounces. Style 27/27, canvas 16/16 locally; typecheck clean.
  - the canvas opens on A again (the owner's choice); A+ and its slider kept.
  - commit 1a657deab [skip ci]; remote run 20261223-041346-1fc3 (build, unit, pictures, motion-set behaviour) going.
  - Part 2 (inventory of every animation and compare entries) started in parallel.
- 2026-12-23T04:24Z Part 2 (exploration, not adoption):
  - inventory of every motion in the library, the shell and the prototypes, with the purpose each would take, in kit/docs/motion.md's appendix; places settled by the owner listed as left.
  - found: 'transition' beside a spring class wins over it in both resolvers, whatever the order ('transition motion-move' moves on 0.15 s; the notch's title pill writes 'transition spring-smooth' and so moves on 0.15 s, not 0.5). Noted in the doc; not fixed.
  - compare entries: the notification column, a Motion switch 'The standard motion' in 'Desktop: notifications and controls on black (compare)' (edge Move 0.4/0.3, content Appear 0.25/0.2; default unchanged); and three in Foundations/Motion: appearing and leaving (the core's 150/120 ms curves vs Appear), a drag's return (0.5 s bounce 0.35 vs Follow 0.3), changes of size (spring-settle vs Resize).
  - pictured off-screen, light and dark; type check clean. Commit c7e8406a2 [skip ci]; remote probe 20261223-042418-9a10 samples the new entries' motion.
- 2026-12-23T04:27Z Part 1's remote run (20261223-041346-1fc3, at 1a657deab): build, unit, pictures and the motion-set part.
  - Everything of this change passed: the style resolver's test for the standard (the nine classes are their tokens' springs, bounce 0; the switch's tokens unchanged), the canvas's 'the standard set is the library's tokens', and every motion-set behaviour check (116 s), with 1068 PASS and no FAIL or UNJUDGED in the picture checks.
  - The run failed on one unit test outside this change: the Files app's 'Linux byte names retain selection and open their own directory after restore' (EEXIST on a folder whose byte name the remote slot's mount transcodes; the test's own comment names that case). The branch changes nothing under apps/files.
  - The remote suite compares no picture with main's, so 'the pictures did not move' is for a hosted run to say.
  - After the coordinator's notes (#3590), 40e857edd: the canvas's Today set has the notification column at 0.45 s (it said 0.22 s); docs/motion.md names the transition-over-spring fault as T614, with the way a developer would naturally write it; the lock screen and the window animation are 'listed by the coordinator as settled; not changed here'. Type check clean; the canvas's motion-set test 8 of 8; the entry pictured. Pushed with [skip ci].
- 2026-12-23T04:37Z The first motion probe (20261223-042418-9a10) told nothing: its script piped the canvas's JSON, which is cut at 64 KB when the command exits, and a knob left from one probe hid the popover for the next. Corrected (the JSON to a file, each probe sets its starting knobs) and started again at 40e857edd: 20261223-043724-0f74. It samples the size entry's card and pill, today and the standard, both ways, and the popover's exit; a popover's entrance and the drag cannot be driven by a knob, so they are not probed.
- 2026-12-23T04:39Z The motion probe, at 40e857edd (remote 20261223-043842-cd55, after two tries that measured nothing because of faults in my script): the new compare entries move as intended.
  - Changes of size, the card: today (spring-settle) grows to 281 for 280, at rest by 726 ms; the standard (Resize) never passes 280, at rest by 640 ms; 90% of the way at 177 and 191 ms. Shrinking: at rest by 733 and 629 ms.
  - The pill: today passes its width (216.25 for 215.53), at rest by 715 ms; the standard does not, at rest by 610 ms.
  - Appearing and leaving, the popover's exit: today (the core's 120 ms ease-in) gone by 161 ms; the standard (Appear's 0.2 s way out) by 276 ms; both start after the entry's 34 ms delay.
  - Not probed (no knob drives them): the popover's entrance, the drag's return, the notification column's new Motion option.
- 2026-12-23T04:40Z preview: canvas kit/t291-round: Desktop: notifications and controls on black (compare); Motion: appearing and leaving, today and the standard (compare); Motion: a drag's return, today and the standard (compare); Motion: changes of size, today and the standard (compare)
- 2026-12-23T05:24Z The standard landed on main as 6bef165b, with D229 and its row in the decisions index: the tokens, the classes, kit/docs/motion.md, the inventory of every motion in the tree and four compare entries. Read on kit run 51248981920, green on both architectures, reference pictures unchanged.
  - No control and no prototype changes its motion with it. Which places take it is the owner's answer in the thread, place by place.
  - The apps coordinator is told. The transition-beside-a-spring fault is T614, next.
- 2026-12-23T05:24Z The coordinator landed the standard on main (6bef165b, with D229; hosted run 51248981920 green on both architectures). The round goes on in the thread: the owner's answer on which places take the standard; the adoption branch will be cut from main.
- 2026-12-23T05:24Z checked: The owner has chosen; the choice is recorded as a decision
- 2026-12-23T06:30Z After a restart of the session (06:29Z): the thread read, nothing from the owner since iteration 4 (04:40Z); the wait on the thread and the message listener run again. Waiting on the owner: which places take the standard.
- 2026-12-23T06:37Z The coordinator's question (06:35Z), settled by reading, no code changed: Appear's scale is 4% (from 96%), not the 85% that enter-scale draws.
  - The popover the owner saw when choosing set A starts from 0.96 (motion-set.ts:106); docs/motion.md:32 and design/motion.md:188 say 4%. D229 gives only the times, no scale.
  - enter-scale and exit-scale draw 85% (backend-rune/src/paint.rs:175), since the framework's skeleton of 2026-12-15; the pages' examples pair enter-scale with Appear, which is wrong today.
  - The open entry 'Motion: appearing and leaving' uses enter-scale on both sides, so its popovers start from 85%: the timing compares fairly, the amount of growth is not set A's.
  - A fix is one number; no library component, shell part or app on main uses either class, only canvas entries and the two demos.
  - Reported to the coordinator, with a proposed note for the owner; waiting for its word on both.
- 2026-12-23T06:37Z The coordinator's word (06:37Z): enter-scale's number changes in place, 0.85 to 0.96. First on kit/t291-round with the Mac's native build, so the entry the owner opens is right; then the same commit alone on kit/t291-enter-scale from main, with the pages' example corrected and the renderer's origin read. The owner is told in the thread once the build is in place.
- 2026-12-23T06:39Z Correction to the entry of 06:36Z: 85% is what backend-rune asks for, not what is drawn. The renderer at our pin keeps a transition's scale within 0.9 to 1.1 (rune-motion's kit_rules), so by its source enter-scale draws from 90%. A probe measures it, and what the scale turns about: remote 20261223-063929-b5c9. The Mac's native build with 0.96 is running.
- 2026-12-23T06:43Z Measured on the remote (20261223-063929-b5c9): enter-scale and exit-scale drew from 90% (0.9000), about the center, or about transformOrigin when the style names it, on the way in and out.
  - Commit 8f00501b2 on kit/t291-round (0.96; the pages' example leaves with exit-scale and says how to give the origin; a note in docs/changes.md). The same change alone on main: bb4fbdfe8, branch kit/t291-enter-scale. Both signed and pushed, [skip ci].
  - Type check clean. A second measurement at bb4fbdfe8 is running (20261223-064255-78f4). The Mac's native build is still running; the owner is told when it is in place.
- 2026-12-23T06:46Z Measured at bb4fbdfe8 (remote 20261223-064255-78f4): the entrance starts and the exit ends at 0.9600, about the center or the named corner. In the owner's entry 'Motion: appearing and leaving' both popovers come in from 96%, from their trigger's corner (smallest scale sampled 0.961 and 0.968). The Mac's native build is in its last step.
- 2026-12-23T06:50Z The Mac's native module for 8f00501b2 is in place (472 s) and matches the branch. The owner is not told yet: the check of the entry waits on the lock that all worktrees' native builds share, held by another worktree's build of the renderer; an Open Preview would wait there too. Reported to the coordinator, with what would lift it.
- 2026-12-23T07:00Z Iteration 5 posted: the owner is told that both popovers in 'Motion: appearing and leaving' grew from 90%, not set A's 96%, and that the entry is right as of a56378c0e.
  - Measured (remote 20261223-065444-2ed6): today's popover leaves at full size, gone by about 163 ms; the standard's shrinks to 96%, gone by about 288 ms.
  - On the coordinator's word, the standard side leaves with exit-scale; the today side still fades alone.
  - The coordinator's hosted run of kit/t291-enter-scale (bb4fbdfe8) is going. The question to the owner is still open: which places take the standard.
- 2026-12-23T07:03Z The coordinator's word (07:03Z): the entry's two commits (3656a169f, a56378c0e) go to main with the adoption branch, not alone; bb4fbdfe8 (kit/t291-enter-scale) lands once its run is read. Waiting on the owner: which places take the standard.
- 2026-12-23T07:06Z Owner, 2026-12-23T07:06Z: 'It's cool to see all this, but what EXACTLY is your ask from me?'
  - The question was unclear: it named places without saying what a yes would do. Asked again as one yes or no, with what changes in each of the four and a recommendation (all four). Nothing is settled by this message.
- 2026-12-23T07:30Z On main at 8ed3e353: what appears starts from 96% of its size, as the standard says; it drew 90%. Run 51268653589 clean on both processors and macOS.
  - The four places that would take up the standard motion still wait for the owner's yes or no.
- 2026-12-23T11:20Z The owner answered which places take the standard motion. Owner, 2026-12-23, 11:20Z:
  - '1. Notification column: the agent working on it already picked the standard spring. Coordinate with it. I believe the delay and maybe other values to be lower.'
  - '2. For appearing and leaving, yes let's move to the spring. For dropdowns and menus: instant entrance, and standard exit.'
  - '3. Motion: yes.' (3 in the question was the return of something dragged.)
  - '4. Resize: yes.'
- 2026-12-23T11:21Z Told the coordinator and T203's agent the answer, and what it changes.
  - Numbers and classes only: fades with no spring of their own, a drag's return, changes of size. To go on one branch from main, on the coordinator's word.
  - Menus and dropdowns have no motion today (D70), so 'instant entrance' already holds and 'standard exit' has to be built. Proposed as its own task, with popovers.
  - Asked: whether to start now, whether the hosted run is enough without a second Mac compile, and who takes the menus.
- 2026-12-23T11:22Z The notification column (the owner's point 1), from T203's agent: it is on the standard as listed (0.4 s in, 0.3 s back; the content 0.25 s and 0.2 s), with a 40 ms delay before its content, which the owner set at 04:47Z. No other value was settled lower.
  - Its agent has asked the owner in T203's thread whether to keep these values or make the column faster than the standard.
- 2026-12-23T11:23Z started
- 2026-12-23T11:23Z The coordinator said yes (#5177): the changes of numbers start now on `kit/t291-adopt`, from main, judged by the hosted run with no second Mac compile. Popovers are included in the owner's answer. Menus and popovers are T760, after this and T744.
- 2026-12-23T11:37Z The adoption is pushed: branch kit/t291-adopt, head a9aaf8ecf. It waits for its hosted run, after T744's.
  - What appears and leaves, a drag's return and changes of size are on the standard motion, as the owner said on 2026-12-23. What the owner had settled before is unchanged.
  - A fault found on the way is fixed in it: a scroll area appeared and left in 0.3 s whatever its class said. The new check line fails without the fix.
  - Checked: types, 95 JavaScript tests, pictures at rest. Its Rust has not been compiled yet; the hosted run is the first.
  - The three entries that compared today's motion with the standard are removed, as today's is now the standard.
- 2026-12-23T12:04Z The joint run (51322932182) was red in two places from the adoption; both are fixed at 9ccee338e on kit/t291-adopt, pushed, not judged yet: the build machine's run waits for a slot, 4th in the line at 12:04Z.
  - motion.rs, the ease-in test: it compared a hand-given ease-in with the default exit, which is a spring now. It names its own curve.
  - The animated number: its row and digits have a spring of their own, which I had moved from spring-settle (0.35 s, bounce 0.15) to Resize (0.3 s, none). The leaving digit was then gone after 104 to 107 ms of a 274 to 290 ms roll, 36 to 39% where the check asks 40. Its spring and its 350 ms are back; the check is untouched.
  - The number's box: the coordinator allows Resize for it alone (12:02Z). It stays with the digits on the old spring: the leaving digits play the row's spring and an element has one, so a split needs one more element around every number. By calculation the split would gain 0.07 pt of overshoot on a 12 pt change, and box and digits would differ by up to 0.5 pt.
  - In the same run, passed: conformance, with the scroll area's own curve (0.4 s for 0.4 asked), behaviour-1 and behaviour-3. behaviour-2 was still going at 12:03Z.
- 2026-12-23T12:04Z What read the old default entrance and exit, or a default spring, without naming it (searched in kit, apps and desktop on this branch; branches not merged are not seen).
  - Changed, and the owner's yes covers it: the now-playing item in the bar (0.25 s in, 0.2 s out; was 0.15 and 0.12).
  - Changed, never judged by the owner on its own: the popup and the blur-fade entries in the canvas, the demo's toasts, pages and chips, the web demo's popover, and test fixtures.
  - On Resize by name, the owner's '4. Resize: yes.': CrossFade's box, the bar item's title width.
  - Settled on their own and not touched, each on a motion it names: the switch (0.25 s, overshoot), the lock screen's leaving (a 0.7 s spring), the notification column's edge and content (0.45 s until T203 lands), the now-playing panel, the notch's content (0.2 s), the shell bar's pill, CrossFade's fade.
  - No motion at all, so nothing to change: the lock screen's avatars, notification banners and rows, dialogs, menus, popovers, tooltips.
  - A drag's return: every drag in the repository names its own spring, so none reads the default.
- 2026-12-23T12:20Z The build machine on 9ccee338e (12:19Z): every test of the four crates passes, the ease-in test among them; the number's exit-visible passes both ways; the cross-fade part passes. One line failed: animated-number.per-place ('drawn together' false).
  - That check has failed on a busy machine before (T283, T433) and passed in the joint run and in T744's. Not shown to be that here: the part runs five times on the same code, waiting for a slot since 12:20Z.
  - Corrected: the leaving digit is gone at about 105 ms on both springs; the roll is what got longer on Resize (274 to 290 ms against 232 to 246). On its own spring it is seen for 41 to 46% of the roll, a small margin over the 40% asked.
  - Head e686a089e: the same code, with that put right in motion.md and the component's comment.
- 2026-12-23T12:25Z The coordinator's joint run 1223q carries e686a089e, all jobs on both architectures (12:23Z). No push to kit/t291-adopt until it is read.
  - animated-number.per-place now makes its second press when it sees the first roll, not after a fixed 80 ms: aa956f1f6, committed here and not pushed. The same assertions.
  - Tried off-screen on the Mac: the second roll starts 18 to 83 ms after the first in 5 of 5, against 84 to 104 with the fixed time, where the leaving digit is drawn for about 105 ms. A press put 400 ms late still fails. Not run on Linux yet.
  - Waiting on the joint run, and on five rounds of the old check on the build machine.
- 2026-12-23T12:58Z The joint run 1223q (51331478591) passed every arm64 suite with e686a089e in it (read 13:00Z; the x86_64 build was still going). For the coordinator to read and land.
  - The five rounds on the build machine failed in 3 of 5: per-place once, exit-visible 4 times in 10 readings, at 38 to 39% of the roll where 40 is asked.
  - The adoption is not the cause of the second: hosted, the leaving digit is seen for 44.4 and 43.1% with it, and 42.7 to 44.5% in 30 readings without it. The build machine spreads from 38 to 47%, and T349 saw the same there.
  - On Resize the hosted readings were 36.0 and 38.9%, so putting the number back on its own spring was right.
  - Proposed to the coordinator, not done: judge exit-visible on hosted runs only, or read the moment between two frames.
- 2026-12-23T13:00Z The coordinator (12:59Z): exit-visible is to read the moment between the last frame that shows the digit and the first that does not, with no verdict when that frame is over 5% of the roll, and the bound left at 40.
  - Tried on the 46 readings in hand: one frame at 60 Hz is about 7% of the roll, so 5% would never give a verdict; and between frames the shares go up, so 40 would let one of the two Resize readings pass.
  - Proposed: the bound at 45 and no verdict over 10%. Own spring then reads 48.5 to 49.1% hosted and 46.0 to 50.9% on the build machine; Resize 39.6 and 40.9%. Waiting for the coordinator's answer; nothing is written yet.
- 2026-12-23T13:03Z The coordinator said yes to 45% and 10% (13:01Z). exit-visible is written that way: c7e0f7953, committed here beside aa956f1f6, not pushed to kit/t291-adopt.
  - Replayed on the recorded readings: the 44 on the number's own spring pass and the two on Resize fail. With every other frame taken out it gives no verdict, 64 of 64.
  - To see it fail on the workflow's machine: run 51338919610, arm64, on kit/t291-exit-break, which holds the number on Resize on purpose and never lands. Waiting for it, 55 minutes at most from 13:03Z.
- 2026-12-23T13:28Z The adoption is on main (acb17735): what appears and leaves, a drag's return, changes of size, a scroll area too. Tested in the joint run 51331478591 (0 FAIL on both architectures and macOS).
  - Left: the check that sees an exit on screen, and T760's menus.
- 2026-12-23T13:29Z The adoption is on main (acb177357), and the coordinator said to go on. The two changes to the animated number's checks are on main's head on a branch of their own, kit/t291-checks (38f5ca588, fe9c84912), pushed, with a run started by hand (arm64).
  - per-place: the second press comes when the first roll is seen, not after 80 ms.
  - exit-visible: when the leaving digit goes is read between two frames; it asks for 45% of the roll, and gives no verdict when the frames are over 10% of it apart.
  - Read together with run 51338919610, which must fail on exit-visible.
- 2026-12-23T13:30Z Run 51338919610, the one that had to fail (the number on Resize's spring, never to land): it fails on the two lines it had to, and on nothing else.
  - exit-visible.first-render: the leaving digit goes at 41.2% of the roll; made-by-a-change: 39.3%. The check asks for 45%.
  - With the number on its own spring the recorded runs give 46 to 51%. The hosted reading of that is run 51344031901, still going.
- 2026-12-23T13:57Z The two check commits passed on main's head: run 51344031901 on fe9c84912 (kit/t291-checks), every arm64 job green; no x86_64 and no macOS, since nothing of theirs changed.
  - exit-visible, the share of the roll in which the leaving digit is drawn: 48.5% and 48.9%, where 45% is asked. per-place passes.
  - With the fault put in (run 51338919610) the same two checks failed, at 41.2% and 39.3%.
  - Ready to land: kit/t291-checks, two commits. The branch kit/t291-exit-break never lands and can be deleted.
- 2026-12-23T14:56Z The last open item, a check that no one-off curve remains: none existed, so it is written. Branch kit/t291-set-check, ac6df3654, one commit on main, not landed.
  - packages/components/test/motion-one-offs.test.mjs fails on a curve or a duration of a component's own in kit/ and apps/. No app has one.
  - 15 files keep one, listed one by one with the reason: what the owner settled in its own round, what follows data, the two pages of choices, the notification column (T203) and the notch's title pill (T614).
  - Seen to fail: three faults put in on real files were each named. Run with node here, not yet in a hosted run.
- 2026-12-23T16:19Z The check for one-off curves is on main (46d500b7d). The agents of T203, T310, and of T555 and T677 are told that the list of exceptions is theirs to update for their own files. T310's three rows are in on its branch, and the check passes there.
- 2026-12-23T16:32Z checked: Components and prototypes use the set, with a check that no one-off curve remains
- 2026-12-23T16:32Z done

## Result

One set of motion: springs with no bounce, 0.25 s in and 0.2 s out (D229). Components, prototypes and Files use it, and a test refuses a curve of one's own that is not on its short list. T760 (menus) and T769 (the fade of a menu in its own surface) go on as tasks of their own.
