---
id: T135
title: Drags follow the pointer without the trip through the app: measured on the Mac, then moved to the interface thread
status: in-progress
owner: t135-draggable
area: kit
created: 2026-12-18
updated: 2026-12-29T23:51Z
blocked: Waiting for the owner: one drag of a window in the canvas, to say that it feels right. The code is on main.
parent: T115
---

## Goal

The owner, 2026-12-18, on the desktop example in the canvas: "There's a fairly big delay when dragging a window (inside the fake desktop) on mac. Any way we can improve that?"

What is known:
- a drag's position goes pointer event, worker thread, the app's handler, a React commit, back to the interface thread, the next frame;
- on Linux with the CPU painter that is 2.3 frames behind the pointer with plain chrome and far more with the translucent material (T115).

The app's own part is small on the owner's Mac (read from the live canvas: 0.8 ms a commit, 0.1 ms for the bridge), so the delay is the trip and the frame.

Three steps:
- (1) the delay from a pointer move to the frame that shows it becomes a number any running app records and the inspect interface reads, so that it can be read from the owner's own canvas after they drag, with no synthetic input;
- (2) an element that follows a drag is moved by the interface thread in the frame of the pointer event, as scrolling already is, with the app told and still the one that decides where it ends (slider knobs, split dividers and dragged windows alike); a design to the coordinator before it is built;
- (3) the frame cost of the material while something moves over a still backdrop, measured on the Mac's GPU painter and cut if it is the larger part.

## Choice

Drags, the four choices left, now written with Draggable. Each has my pick first; you can answer with four letters, for example: a a a a.

The shape you chose:

```tsx
const Knob = tiwi(Draggable)`
size-[18px]
rounded-full
`;

<Knob
place={[place, 0]}
handle={track}
grab="center"
constraints={[axis("x"), stops(ticks), within("parent")]}
onDrag={e => setPlace(e.placed[0])}
/>
```

(1) How are the constraints written?

a) An ordered list of small named constraints, as above, the same in Rust; where two disagree the last one wins. My pick.

b) A builder chain: constraints={drag().axis("x").stops(ticks).within("parent")}.

c) Flat props on Draggable: axis="x" stops={ticks} within="parent". Shorter for a slider, but the order between them can no longer be said.

(2) How does a constraint or the handle name another element?

a) By ref (handle={track}), plus the words "parent" and "siblings". My pick.

b) By its test id, as the handle is named today.

c) Both.

(3) Who places the dragged element?

a) The app, through place, from the position the constraints gave it (e.placed), so it never repeats its limits. The interface thread draws one frame ahead and the app keeps the last word. My pick.

b) The app, from the raw travel of the pointer, as today.

c) The interface thread alone; the app is only told where it ended. A larger exception to the rule that the app's state decides.

(4) App code on the interface thread?

a) Declared constraints only for now. JavaScript functions there are feasible (measured on Linux arm64 only) and are built when the first case needs them, likely reordering a list or the dock: about four weeks then. My pick.

b) Build JavaScript functions right after the constraints: about four weeks.

c) A second, embedded engine: five to six weeks.

d) A restricted subset compiled to an expression tree: about five weeks.

The constraints themselves are about two weeks to build. Fourteen cases are written out in kit/docs/proposals/drag-constraints.md (slider, split view, column resize and reorder, sheet heights, crop rectangle, dock reorder and others).

1. a a a a: all four as picked; build it
2. I answer with four letters

Lean: 1

## Answer

- 2026-12-23T07:07Z option 1: a a a a: all four as picked; build it

## Done when

- [x] Pointer-to-frame delay of a drag recorded by any app and read through the inspect interface; the owner's canvas read after a drag, with the numbers
- [x] A design for interface-thread drags read by the coordinator; then built: a dragged element is at the pointer's position in the first frame after the event, held by a check;
  - press, release, cancel and the final position as today
- [ ] The material's frame cost on the Mac's GPU painter while a window moves, measured; cut if it is the larger part
- [ ] The workflow run read by the coordinator; landed on main; the owner confirms the feel

## Log

- 2026-12-18T02:43Z started
- 2026-12-18T03:02Z Step 1 on kit/t135-1.
  - Changes kit-core (protocol: track event gains 'input', Batch gains 'input', Request::Drags; inspect op 'drags') and the backend (new drags.rs, range.rs, lib.rs, inspect.rs): the coordinator needs to type-check macOS, rebuild and restart the canvas when landing.
  - JS: reconciler names the handled input in the next batch; canvas control op and 'kit-canvas drags'.
  - First version asked the renderer for presentation feedback per commit and made the app fall behind (40 ms answers: 69 -> 475 ms);
  - dropped, the display time comes from the frame's pacing (macOS) or its encoding. Recorded vs window_drag.py on Linux: plain 26 vs 29 ms, material 100 vs 104 ms, 40 ms answers 76-80 vs 71-83 ms.
  - Cost: 40 ms answers 69.6-70.9 ms with the record vs 69.0-70.3 on main; plain 30.8-31.8 vs 28.0-31.8.
- 2026-12-18T03:18Z Step 2: design in kit/docs/proposals/interface-thread-drags.md on kit/t135-2 (docs only, no run). Not built.
- 2026-12-18T03:18Z Step 3 (Linux, CPU painter, window_drag bench, a window moving over the still wallpaper; median encode per frame, scale 1 / 2; remote runs 20261218-030859-a8be and 20261218-031350-88ef).
  - Plain 9.7/17 ms, material A 42/100. Radius 8: 34.6/90, radius 48: 47/112.
  - Saturation 1 and a fully opaque fill: no change (the blur is computed under an opaque fill). No shadow: about 2 ms less.
  - Only the moving window in material: 26.4/74.6 (its own blur +17/+57, in proportion to its area: a quarter of the area 14.1/39.7).
  - Only the still window in material, the plain one moving over it: 25.4/44.8 (it is blurred again whole, its backdrop unchanged); apart: 11.5/16.5. No profiler on the remote (no perf, not root).
- 2026-12-18T03:32Z Coordinator: read the design for interface-thread drags (kit/docs/proposals/interface-thread-drags.md on kit/t135-2) in full.
  - Accepted as the thing to build: an element declares that it follows a drag (follow: handle, axes, within, step or stops, grab);
  - the interface thread draws the app's latest placement plus only the travel the app has not answered yet, so the element is at the pointer in the frame of each input, never moves twice, and ends exactly where the app puts it;
  - the app's code is unchanged.
  - Built opt-in, first for the desktop example's windows (with a switch back to today's path so both can be felt) and the slider (knob and fill in the same frame, shown in a compare entry, not yet the component's default).
  - Whether showing a place for one trip before the app has produced it is acceptable under D70 is the owner's call and is asked in the inbox; the typed-keys exception (D76's refinement) is the precedent.
  - Step 3's Linux numbers noted: the material costs 42 ms a frame at scale 1 and 100 ms at scale 2 on the software painter against 10 and 17 plain, because every blurred region is copied and blurred again in full on every frame, also a still window the moving one passes over;
  - four candidate cuts listed, none started until the Mac's numbers are read from the owner's session.
- 2026-12-18T03:32Z asked: Dragging: may an element follow the pointer on the interface thread, one step ahead of the app?
  - Today a dragged window, slider knob or divider is placed by the app, so it trails the pointer by the trip to the app and back (about 2 frames with plain chrome on Linux, more when the app is slow).
  - The proposed fix: an element declares that it follows a drag, and the interface thread draws it at the pointer at once, as scrolling already works;
  - the app still gets every move and still decides where the element ends, and the element always ends exactly where the app put it.
  - The cost is against D70 (a late frame rather than a frame the app has not produced): for one trip the element is drawn where the app is expected to put it, not where it has put it.
  - It is the same kind of exception you accepted for typed keys (drawn at once; a field can opt into the app answering first).
  - It is being built opt-in, with a switch in the desktop example so you can feel both.
  - (1: Yes: opt-in per element, and our components (window chrome, slider, split view) opt in (Recommended);
  - 2: Yes, but only where the delay is felt on macOS; on our OS the compositor moves windows and the components stay as today;
  - 3: No: keep D70 strict for drags; only cut the frame cost and the trip itself;
  - 4: Let me feel the switch in the canvas first, then decide)
- 2026-12-18T03:46Z Step 2 build on kit/t135-3 (from kit/t135-1, main merged).
  - Core: props Follow (handle, axes, within, step, stops, grab, value), bind targets w and h, kit_core::follow::place (pure, tested: axes, limits, steps, stops, centre grab, right to left), Drawn.following.
  - Backend: follow.rs (the offset = place(now) - place(answered), set where the answering batch is applied), view.rs, range.rs, lib.rs, drags.rs (stage input-followed), inspect drawn.
  - React: follow prop; an input whose handler commits nothing is answered by a batch of no ops. Kit-core and backend change: macOS type-check and rebuild when landing.
  - Desktop example: windows declare follow; switch Dragging (follows the pointer, default / through the app) on the entry.
  - Bench (remote, scale 1): plain 31.6 -> 21.2 ms; plain with 40 ms answers 70.3 -> 20.6 ms; material A 98.4 -> 50.9 ms (now the frame's own 42 ms encode); through the app every number as before.
  - New checks pass: follow-first-frame, follow-recorded, follow-lands, follow-app-decides (an app that clamps where the declaration did not ends where the app put it, no frame going back);
  - they fail through the app, as they should.
- 2026-12-18T03:49Z checked: Pointer-to-frame delay of a drag recorded by any app and read through the inspect interface; the owner's canvas read after a drag, with the numbers
- 2026-12-18T03:49Z Step 1 landed on main (44c1dab) on run 50213319526, read by the coordinator (16 of 16, the macOS compile included);
  - two doc conflicts with the reorganization's doc stage resolved by keeping both sides, the code as tested.
  - The Mac module rebuilt (65 s), the owner's canvas, the Tasks app and the reference window reopened; canvas healthy (136 entries).
  - The new request answers on the owner's session: clock is the platform's event time and the display time is reported, no drag recorded yet.
  - A read-only wait is running that prints the delay by stage once the owner has dragged. Step 2 on Linux so far (agent's bench, scale 1, through the app against following): plain 31.6 to 21.2 ms;
  - with 40 ms answers 70.3 to 20.6 ms; translucent 98.4 to 50.9 ms, of which 42 is the frame's own cost.
  - A behaviour job in the step's run spent 38 minutes in its package install (a mirror): the third such case tonight, T136.
- 2026-12-18T03:49Z Correction by the coordinator: the first done-when item was ticked too early (the tool has no untick). The recording is built and on main; the owner's canvas has not been read after a drag yet.
  - Treat the item as open until the numbers are in this log.
- 2026-12-18T03:53Z Step 2 on kit/t135-3 (main with step 1 merged, 997dcd3): slider follow mode (opt-in prop, not the default): the knob follows the catcher's drag (x, within the control, centre grab, steps once the width is known), the fill's width bound to the knob's value (bind w);
  - compare entry 'Slider: follows the pointer / today' with an Answer knob. Checks follow-slider.first-frame, knob-and-fill, release, cancel pass on the remote with 40 ms answers;
  - first-frame fails with follow removed. kit/docs/drags.md (reference, D70 open), protocol.md (follow, bind w/h, a batch with no ops naming an input, the followed stage), README index.
  - CI run 50220469141 started by hand (the last push was docs only).
- 2026-12-18T04:31Z Read from the owner's own canvas after a drag in the desktop example (window at scale 2, a 60 Hz display, the translucent chrome): 151 pointer inputs, 9 merged;
  - delay from the pointer input to the frame's display time: median 48.7 ms (about three frames), p95 65.3, worst 65.4.
  - By stage, median: 16.6 ms from the platform's event time until the interface thread handles it; 2 ms to the app's thread;
  - 0.1 in the handler; 6.2 until the commit is sent; about 0 to submit and apply it;
  - 15.7 from applied to the frame drawn; 10 from drawn to its display time.
  - Frame intervals while dragging: median 16.6 ms, p95 34.4 (some frames take two intervals), worst 360. The coordinator's reading: the app's trip is about 7 of the 49 ms;
  - most of the rest is waiting on frames (an input waits a whole frame to be handled, and the answer waits for the next one), which points at the interface thread being busy drawing for most of each interval with the translucent chrome.
  - So on the Mac the frame's cost is the larger part, and step 3 matters as much as step 2. Not yet known: how much of the 15.7 ms is drawing and how much is waiting for the frame;
  - the record needs the frame's own drawing time to tell.
- 2026-12-18T04:37Z Drag record made conclusive (kit/t135-3): each held frame's start, update, encode, present call, GPU time where reported, damage, paint misses, busy and idle per interval, the five slowest frames and the last 60;
  - per input, the start of the frame whose update handled it (input-frame, frame-ui);
  - the app's stages now on the backend's clock through a new native now() (JS's own clock ran ~2 ms apart: the negative sent-submitted), and handled-sent split at React's commit start (handled-committing, committing-sent).
  - Core protocol (InputAnswer.committing) and node-host (now) change: macOS type-check and rebuild.
  - Linux reading: long intervals (220-280 ms) are idle (busy ~1 ms: the pointer held still after the press), not slow frames; held frames are 43.5 ms busy, 42 of it encode;
  - submitted-applied 44 ms is the batch waiting behind the frame being encoded. Also fixed: 'centre' in a core name failed the spelling unit test; follow-first-frame paced for slow runners.
- 2026-12-18T04:37Z From the agent, on the owner's numbers (kit/t135-3, pushed):
  - the record now carries each held frame's own parts (update, encode, the present call, busy and idle per interval, the five longest intervals in full) and, per input, the frame whose update handled it, so waiting for a frame and drawing it can be told apart at the next reading;
  - every stage is on one clock (the negative step was two clocks a few ms apart);
  - the 6 ms between handler and commit is split at React's commit start (expected: the whole desktop renders again on each move, because the windows' places live in its root).
  - What following will do on the Mac: it removes the app's trip (about 9 ms) and the wait from applied to the next frame, so the median goes from about 49 to 30 to 40 ms and the p95 should drop more;
  - the frame-long wait before an input is handled stays, so the frame's cost is the lever, and the first cut (keep a blurred region's result while what is under it is unchanged) is started as a renderer patch.
  - The step's first run failed on a spelling check (centre in a core name) and a frame count too strict for a slow runner, both fixed.
- 2026-12-18T04:39Z From the agent: the first blur cut as it can be built and proven on Linux is in the software painter only (keep each blurred region's result while its geometry and the pixels it samples are byte for byte the same; bit-identical by construction).
  - It will not change the Mac's numbers: the Mac draws with the GPU painter, where the blur is a pass split, a backdrop copy and a pyramid rebuilt every frame, and the equivalent there needs a retained texture per region and a key taken from the scene for "nothing under it changed";
  - a larger patch, provable only in the macOS test VM.
  - Coordinator: agreed to finish the software cut, land the follow change with the conclusive record first, then read the owner's next drags, once with translucent and once with opaque chrome, before the GPU version is written.
- 2026-12-18T04:54Z Step 3 cut (a) as a proposed renderer patch on 5132c7e: kit/patches/rune/proposed/cpu-blur-keep.patch (branch kit/t135-4).
  - The CPU painter keeps up to 8 blur results (48 MiB) and reuses one when the record's plan and the window pixels it samples are byte for byte the same (bit-identical by construction);
  - a moving record pays no copies; RUNE_CPU_BLUR_KEEP=0 turns it off.
  - Linux, Files dragged 3 s, encode per frame keep off -> on: scale 1 41.9 -> 28.8 ms (delay 50.6 -> 39.0), scale 2 102.6 -> 82.2 ms (delay 112.5 -> 92.5); opaque chrome 11.3 -> 9.8 / 16.9 -> 16.7.
  - Proof: 18 screenshots of a drag sequence byte-identical off/on; picture suite (snapshots.sh at scales 1 and 2, blur and blur-scroll checks) passes; Materials pictures byte-identical off/on.
  - The patch notes sketch the GPU version's scene key (no code). Next cut proposed: (b) blur only what shows (no pixel change).
- 2026-12-18T05:08Z Step 3, cut (a), from the agent: a renderer patch for the software painter (keep up to 8 blur results, reuse when the plan and the sampled pixels are byte for byte the same; bit-identical).
  - Measured on Linux, a window dragged for 3 s: encode per frame 41.9 to 28.8 ms at scale 1 and 102.6 to 82.2 ms at scale 2 with translucent chrome; delay 50.6 to 39.0 ms and 112.5 to 92.5 ms;
  - 18 screenshots and the picture suites byte-identical with it on and off. To be read by the coordinator and pushed to the fork after step 2 lands.
  - Next candidate (b): do not blur what opaque content covers (no pixel changes; the same idea is a scissor on the GPU).
  - Step 2's run stalled 24 minutes in three jobs' container start because the branch predates the prepared image; the agent merges main.
- 2026-12-18T05:15Z kit/t135-3: main merged (prepared CI image, the 05:00 stack, pin 5132c7e);
  - conflicts in props.rs (follow beside the new scroll props) and the components' desktop test app (the following slider moved to a row of its own so the joined buttons keep their width);
  - desktop part and materials checks pass on the remote;
  - CI running. kit/t135-4 (merged with t135-3): blur-keep checks in the prototypes part (same pixels keep off/on, 10 shots; cheaper with it on, a timing check) pass on the remote with the patch applied (encode 42.3 -> 25.1 ms);
  - they will fail 'cheaper' on CI until the pin moves to the patched fork commit. drags.md: the keep, and the GPU version's design (the scene key).
- 2026-12-18T05:24Z Main's run 50219802355 on step 1 (44c1dab) failed in one job, behaviour-1 (arm64), at the container's start (the slow package mirror, before the prepared image); no test failed.
  - The two later runs on main, which contain step 1, passed in full (50223761719, 50228891487).
- 2026-12-18T05:32Z Step 2 (kit/t135-3): run 50230193812 with main merged passed in full, read by the coordinator.
  - Not landed yet: T127 reached main just after and conflicts in three materials files, and T133b rewrites the same files next; the agent merges both once, then step 2 lands after T133b.
  - Step 3's software blur cut is ready as a patch on kit/t135-4 with two checks (same pixels with it on and off; cheaper), read after step 2 is on main.
- 2026-12-18T05:35Z kit/t135-3: merged origin/main (T127) and origin/kit/t133b;
  - the Dragging switch now lives in useDesktopSwitches beside the material and the looks, its row on the screen corners' switches (Follows the pointer by default / Through the app);
  - corners.switches-kept includes it; the prototypes part passes on the remote (follow checks, switches-kept).
  - CI running.
- 2026-12-18T05:46Z CI run 50233081297 on kit/t135-3 (7b7659c): every arm64 job and macOS green;
  - x86_64 behaviour-3 failed follow-recorded (29 followed inputs against a bound of 30, on a slow runner; it does not decide the run). kit/t135-4 merged with kit/t135-3 locally, the bound lowered to 25;
  - held unpushed until step 2 is on main (its CI fails blur-keep.cheaper until the pin moves to the patched fork commit).
- 2026-12-18T05:46Z Step 2's second run (50233081297, main and the rounded-corners branch merged) passed on arm64 and macOS, read by the coordinator;
  - one x86_64 check failed on a bound that counts inputs (29 against 30 on a slow runner), to be made independent of the runner's speed.
  - Not landed: two other landings reached main during the run and conflict in two files, so the agent merges main once more and the landing follows that run.
  - Bottleneck noted: three branches that touch the same prototype files each needed a merge and a 15 minute run after every other landing;
  - the next ones are sequenced so that one lands before the next starts its final run.
- 2026-12-18T06:02Z kit/t135-3 merged with main again (T133b squash, T128); follow-recorded now judged in proportions (3/4 of numbered moves drawn by following; followed delay at most 3/4 of the trip through the app).
  - CI run 50234846778 on 0854bf0: arm64 and macOS green, x86 green but conformance still running at the verdict.
- 2026-12-18T06:09Z kit/t135-4: merged main;
  - window_drag.py pressed the Files view control since the unified toolbar (0 frames on main, checked on the remote),
  - now presses the bar's widest free stretch found from the tree (kitapp.bar_grab; 33 frames, following 57 ms vs through the app 122 ms median, material, scale 1) and exits with an error when no frame showed the window moved;
  - blur_keep() uses the same grab; blur-keep.cheaper prints SKIP 'waiting for the pin' while keep on and off encode the same (50.0 vs 50.5 ms);
  - the pin's move removes that branch. Remote: materials, blur-keep and corners parts 0 failures.
- 2026-12-18T06:11Z Step 2 landed on main as 906ab854 (signed); run 50234846778 read by the coordinator.
  - The Mac's native module rebuilt from main and the owner's canvas, Tasks app and reference window reopened; health ok, 132 entries; the new drag record answers on the open canvas (no inputs yet).
  - Step 3's software blur patch reviewed by the coordinator against the fork's source (the key covers every field the blur reads; the first pass reads the region plus one pixel; the comparison is exact) and pushed to the fork as 4ea55727318b85b263cfedba8dbfc12b935b81f9;
  - the agent moves the pin on kit/t135-4. Asked of the owner: two drags in the desktop example, with translucent and with opaque chrome, for the Mac reading.
- 2026-12-18T06:12Z kit/t135-4 3dbd676d: pin moved to the fork's 4ea5572 (CPU blur keep, reviewed and pushed by the coordinator); blur-keep.cheaper's SKIP branch removed;
  - the patch's note is in patches/rune/README.md, proposed/cpu-blur-keep.patch removed. Backend dependency change: the renderer rebuilds. cargo update -p rune changes nothing on the remote.
  - CI run 50237974860.
- 2026-12-18T06:49Z Run 50237974860 (3dbd676d) failed blur-keep.same-pixels on both arches (shots 02 and 08 differ, both mid-drag). Cause found: the check, not the keep.
  - On CI a frame costs 268 ms keep off / 170 on (49/33 on the remote), and the mid-drag shot was taken a fixed 0.3 s after the move, so it caught whichever frame was on screen.
  - Reproduced on the remote with the app on one core (360 ms frames): mid-drag shot 04 differs, twice.
  - Fix: the mid-drag shot waits for idle like the after-drag shot (two passes on one core), and a failure now reports pixel count, box and size of difference and keeps the pictures in the CI logs.
  - One more on one core: after-drag shot 05 differed once (325k px in 219,46-1133,760, a window's area), so I am recording window bounds per shot to see whether the window itself landed elsewhere.
  - The remote is unreachable at the moment.
- 2026-12-18T07:01Z The remote machine was unreachable from about 06:50Z; the one-core diagnostic moves to the local build machine through build/locks/heavy.
- 2026-12-18T07:16Z Diagnostic on the local build machine (remote unreachable), app on one core, frames 530-930 ms under load:
  - same-pixels differs in shots where the windows are at other places or stacked differently in the pictures (270k-620k px), while the tree gives the same window bounds in both runs:
  - the capture showed a frame older than the app's state.
  - Not the keep (it only replaces a blur's result). Fix: each shot waits for idle and for the frame counter to hold 0.8 s each side of the capture;
  - a shot still drawing after 20 s is listed, and differences only at such shots print UNJUDGED;
  - a failure reports pixels, window places and keeps the pictures in the CI logs. follow-first-frame: UNJUDGED when it drew too few frames with under 2 free cores or over 15 ms wait a move (kitapp.Others).
- 2026-12-18T07:36Z kit/t135-4 cf85e230 pushed, CI run 50249350163:
  - main merged (renderer pin from main, 94b58ee9, which carries the keep; own pin change dropped; the keep's note sits before the scroll fade's in patches/rune/README.md). blur-keep:
  - each shot waits for idle and for the frame counter to hold 2.5 recent frames' time (50 ms to 0.8 s) each side of the capture;
  - prints how many shots were judged, and a NOTE line when under half; cheaper is read on one long drag of Messages (16 frames after the first).
  - Build machine, 4 runs: one core twice and all cores twice, 10 of 10 shots judged and same pixels each time, cheaper 974->655, 515->417, 117->88, 321->272 ms; 40 s a run when idle.
- 2026-12-18T07:50Z Run 50249350163 (cf85e230): all arm64 and macOS green; x86_64 green but conformance still running when read. blur-keep 10 of 10 shots judged and same pixels on both arches;
  - cheaper 262.8->169.9 ms (arm64), 159.5->107.0 (x86_64); follow-first-frame passes on both.
  - Ready for the coordinator to land.
- 2026-12-18T07:51Z kit/t135-4 landed on main as b9b31acd (signed) on run 50249350163, read by the coordinator through the status tool and the agent's report (arm64 and macOS green; blur-keep 10 of 10 shots judged on both architectures).
  - Checks, the bench and docs only.
- 2026-12-21T02:07Z reworded: Dragging: may an element follow the pointer on the interface thread, one step ahead of the app?
  - Today a dragged window, slider knob or divider is placed by the app, so it trails the pointer by the trip to the app and back (about 2 frames with plain chrome on Linux, more when the app is slow).
  - The proposed fix: an element declares that it follows a drag, and the interface thread draws it at the pointer at once, as scrolling already works;
  - the app still gets every move and still decides where the element ends, and the element always ends exactly where the app put it.
  - The cost is against D70 (a late frame rather than a frame the app has not produced): for one trip the element is drawn where the app is expected to put it, not where it has put it.
  - It is the same kind of exception you accepted for typed keys (drawn at once; a field can opt into the app answering first).
  - It is being built opt-in, with a switch in the desktop example so you can feel both.
  - (1: Yes: opt-in per element, and our components (window chrome, slider, split view) opt in (Recommended);
  - 2: Yes, but only where the delay is felt on macOS; on our OS the compositor moves windows and the components stay as today;
  - 3: No: keep D70 strict for drags; only cut the frame cost and the trip itself;
  - 4: Let me feel the switch in the canvas first, then decide)
- 2026-12-21T03:27Z answered: I think the problem with that is how do we let app specify constraints as to how things get dragged.
  - Either we provide a library like Floating UI, that runs on the UI thread and lets apps declare contraints that will be enforced on the UI thread, OR we let apps run code on the UI thread.
  - Through worklets for JS, and just native Rust code for rust. What do you think? We might need this escape hatch regardless at some point.
- 2026-12-21T03:29Z asked: Your question: how does an app say how a thing may be dragged, if the interface thread moves it before the app answers?
  - A set of declared constraints enforced on that thread (as Floating UI does for placement), or app code running on that thread (worklets in JS, native code in Rust)? What I think: both, in that order.
  - What exists today. The opt-in drag that follows the pointer already takes declared constraints, enforced on the interface thread:
  - which part is the handle, the axes, a rectangle or an element it must stay within, a step, a list of stops it snaps to, and a number it drives (a slider's value, a column's width) that other elements can be bound to in the same frame.
  - The slider uses it. The app still gets every move and has the last word: the element always ends where the app puts it.
  - So when the declared constraints and the app's own rule agree, nothing is seen; when they differ, the element corrects itself one trip later. Declared constraints first.
  - They cover what we have and what the first apps need: window chrome, slider, split view, column resize, a sheet that snaps to heights, a reorder along one axis.
  - They cost nothing per frame, cannot make a frame late, and read the same in TSX and in Rust.
  - Where a case is missing I would add a named constraint (for example: stay within a parent while leaving a margin, resist past an edge with the scroll's own stretch, snap to the nearest of other elements' edges) before reaching for code.
  - Code on the interface thread as the escape hatch, in Rust first.
  - In Rust it is natural: a function the component hands over, called on that thread with the pointer's position, returning where the element goes.
  - It arrives with the Rust interface, which you have just put later.
  - In JS it is a much bigger thing:
  - a second JavaScript engine instance on the interface thread, a build step that lifts the marked function and what it captures out of the component, rules for what such a function may touch, and, the real cost, a garbage collector that can pause the one thread whose whole purpose is never to be late.
  - I would not build JS worklets until a real case has shown that declared constraints cannot express it and that it cannot wait for Rust.
  - So the proposal: say yes to the opt-in follow with declared constraints for our components now;
  - write down, in the drag's document, the escape hatch as designed-for (a constraint can later be a Rust function with the same inputs and outputs as the declared ones, so nothing in the protocol has to change shape);
  - no JS worklets for now.
  - (1: As proposed: declared constraints now, our components opt in; Rust code on the interface thread later as the escape hatch; no JS worklets for now;
  - 2: Declared constraints now, and design JS worklets now too (a proposal with costs first);
  - 3: Let me feel the switch in the canvas first, then decide;
  - 4: Something else (I'll write it))
- 2026-12-21T03:52Z answered: option 2 (Declared constraints now, and design JS worklets now too (a proposal with costs first)); Let's take some inspiration from FloatingUI for the API.
  - And yeah, let's look at the feasibility for worklets.
- 2026-12-21T03:53Z Constraints API and interface-thread code: two proposals for the owner (Floating UI-inspired declared constraints; feasibility and costs of code on the interface thread) and a draft decision record, on kit/t135-constraints.
  - Started.
- 2026-12-21T03:54Z Owner, 2026-12-21: option 2, 'Declared constraints now, and design JS worklets now too (a proposal with costs first)'; 'Let's take some inspiration from FloatingUI for the API.
  - And yeah, let's look at the feasibility for worklets.'
  - An agent writes both proposals (the constraints API; code on the interface thread: feasibility and costs) and drafts the record; nothing is built before the owner's choice.
- 2026-12-21T03:57Z Spike started on the remote build machine (run 20261221-035727-8d74, branch kit/t135-constraints, throwaway files under kit/tests/spikes/, to be removed from the branch's head):
  - JavaScript functions called from native code on Node's main thread, as the drawing loop holds it, while a worker stands in for a busy app;
  - per-call cost and the worst pause over a minute at 120 frames a second.
- 2026-12-21T04:03Z Spike, first part (remote run 20261221-035727-8d74, Linux arm64 container, Node 26.15, a busy worker standing in for the app): a small JavaScript function called from native code on Node's main thread while that thread is held inside a native call, as the drawing loop holds it.
  - One call, Node-API round trip included: 0.1 to 0.3 us median. Over a minute at 120 frames a second, 4 calls a frame: a clamp returning an array, worst 40 us;
  - writing into shared memory, worst 0.98 ms (one call); snap to 200 guides, worst 1.46 ms (one call);
  - a careless function making 2,000 objects a call, worst 2.7 ms, 593 minor collections of the main isolate a minute, longest 2.66 ms.
  - Node's vm timeout as the budget costs 50 us a call median, 8.7 ms worst: not usable per call. A function that never returns under a 5 ms vm timeout is stopped after 7.1 ms median, 17 ms worst.
  - A second part is running: a control with no call (the machine's own pauses) and a budget kept by V8's own TerminateExecution from a watchdog thread.
- 2026-12-21T04:15Z Spike, second and third parts (remote runs 20261221-040342-80aa, 20261221-040714-2007):
  - a budget kept by V8's own TerminateExecution from a watchdog thread costs nothing per call and stops a function that never returns in 4.7 to 6.0 ms at the median, 7.8 ms worst, with a 4 ms budget, the engine going on afterwards;
  - a control with no call paused up to 0.73 ms on that machine;
  - the snap function's rare 1 to 2.5 ms pauses stayed with V8's optimizing compilers off and are not the collector, so their cause is not established.
  - Spike removed from the branch's head (kept at 9a582750).
- 2026-12-21T04:15Z Done for review on kit/t135-constraints (head b7d3a7e8, docs only):
  - kit/docs/proposals/drag-constraints.md (an ordered list of declared constraints after Floating UI, e.placed back to the app, fourteen cases, the migration of follow; options A1 to A4), kit/docs/proposals/interface-thread-code.md (our threads, others, five ways with costs, the spike; recommended: declared constraints now, JavaScript functions on the main thread's own engine when a case needs them, about four weeks), and a draft D206 with its rows in decisions/README.md and specs/open-questions.md, a note in spec 13 section 1, a line in the kit plan, and drags.md pointing at D206.
  - D206 was free on origin/main, kit/t289-display-scale and kit/t244 (and every other remote branch).
- 2026-12-21T04:17Z asked: Drags: the two proposals you asked for are written. Four choices, each with my pick first.
  - (1) How are drag constraints written?
  - (a) An ordered list of small named constraints, the same in Rust; my pick. Example: constraints = [axis('x'), stops(ticks), within('parent')]. The last one wins.
  - (b) A builder chain.
  - (c) Flat props on the element, as Motion does.
  - (2) How does a constraint name another element?
  - (a) By ref, plus the words 'siblings' and 'parent'; my pick.
  - (b) By its test id, as the handle is named today.
  - (c) Both.
  - (3) Who places the dragged element?
  - (a) The app, from the place the constraints gave it, so it stops repeating its limits; my pick.
  - (b) The app, from the raw travel, as today.
  - (c) The interface thread alone, the app only told where it ended. A larger exception to the rule that the app's state decides.
  - (4) App code on the interface thread? Finding: JavaScript functions are feasible and cheaper than I feared.
  - While we draw, Node's own engine sits idle under the interface thread and can be called directly:
  - 0.1 to 0.3 microseconds a call, and a runaway function can be stopped in about 5 ms. Measured on Linux arm64 only;
  - macOS and x86_64 not yet.
  - (a) Declared constraints only for now; build JavaScript functions when the first case needs them (likely list or dock reorder), about four weeks then; my pick.
  - (b) Build JavaScript functions right after the constraints, about four weeks.
  - (c) A second, embedded engine (QuickJS), five to six weeks.
  - (d) A restricted subset compiled to an expression tree, about five weeks. Rust functions come in every case once the Rust interface exists. The constraints themselves are about two weeks to build.
  - Fourteen cases are written out with them (slider, split view, column resize and reorder, sheet heights, crop rectangle, dock reorder and others) in kit/docs/proposals/drag-constraints.md;
  - the feasibility study is kit/docs/proposals/interface-thread-code.md.
  - You can answer with four letters, for example: a a a a.
- 2026-12-21T04:17Z D206 and the two proposals landed on main (b38a4f93, docs). The coordinator read the record: the owner's words quoted, the reading labeled as the coordinator's. The four choices are in the owner's inbox, inline.
- 2026-12-22T07:46Z answered: What shape is the API going to take? Is that a hook that generates properties? Or a new Drag element that can wrap children? Give me an example.
- 2026-12-22T07:47Z Owner, 2026-12-21, in the task's answer, before choosing: 'What shape is the API going to take? Is that a hook that generates properties? Or a new Drag element that can wrap children? Give me an example.'
  - The coordinator answers in the task with the three shapes side by side, and asks which. The four earlier choices come back after it, since the shape changes how the first two read.
- 2026-12-22T07:47Z asked: Drags: which shape does the interface take? Your question, answered with the same slider knob written three ways. As proposed, it is neither a hook nor a wrapper: it is one prop on the element that is dragged. ```tsx <Knob style={{ abs: [place, 0] }} follow={{ handle: track, grab: "center", constraints: [axis("x"), stops(ticks), within("parent")], }} onTrack={e => setPlace(e.placed[0])} /> ``` Looking at it again with your question, I would change it to a base element, as Pressable is for presses. The dragged element starts from it, and the drag's parts are ordinary typed props: ```tsx const Knob = tiwi(Draggable)` size-[18px] rounded-full `; <Knob place={[place, 0]} handle={track} grab="center" constraints={[axis("x"), stops(ticks), within("parent")]} onDrag={e => setPlace(e.placed[0])} /> ``` A hook would look like this. The hook holds the place, so the component writes less, but the place then lives in the hook and not in the app's state, and its result must be spread onto the element, which our component rules forbid: ```tsx const drag = useDrag({ handle: track, constraints: [axis("x"), stops(ticks), within("parent")], }); <Knob {...drag.props} /> ``` A wrapper would look like this. It adds a box to the layout that is not the knob, and the knob is then placed by something it cannot see: ```tsx <Drag handle={track} constraints={[axis("x"), stops(ticks), within("parent")]} onDrag={…}> <Knob /> </Drag> ``` In all of them the constraints are the same list of plain data, because the interface thread must be able to read them without running app code. Rust gets the same shape. The four earlier choices (how constraints are written, how one names another element, who places the element, app code on the interface thread) come back right after this one. (1: A base element, Draggable, that the dragged element starts from (my pick); 2: One prop on any element, as first proposed (follow); 3: A hook; 4: A wrapping Drag element)
- 2026-12-23T03:47Z answered: option 1 (A base element, Draggable, that the dragged element starts from (my pick))
- 2026-12-23T03:47Z The owner, 2026-12-23, in the task's answer: the interface is a base element, Draggable, that the dragged element starts from (option 1).
  - The proposal (kit/docs/proposals/drag-constraints.md) is rewritten to that shape when the four remaining choices are answered; they go back to the owner now, written with Draggable.
- 2026-12-23T03:47Z asked: Drags, the four choices left, now written with Draggable. Each has my pick first; you can answer with four letters, for example: a a a a. The shape you chose: ```tsx const Knob = tiwi(Draggable)` size-[18px] rounded-full `; <Knob place={[place, 0]} handle={track} grab="center" constraints={[axis("x"), stops(ticks), within("parent")]} onDrag={e => setPlace(e.placed[0])} /> ``` (1) How are the constraints written? a) An ordered list of small named constraints, as above, the same in Rust; where two disagree the last one wins. My pick. b) A builder chain: constraints={drag().axis("x").stops(ticks).within("parent")}. c) Flat props on Draggable: axis="x" stops={ticks} within="parent". Shorter for a slider, but the order between them can no longer be said. (2) How does a constraint or the handle name another element? a) By ref (handle={track}), plus the words "parent" and "siblings". My pick. b) By its test id, as the handle is named today. c) Both. (3) Who places the dragged element? a) The app, through place, from the position the constraints gave it (e.placed), so it never repeats its limits. The interface thread draws one frame ahead and the app keeps the last word. My pick. b) The app, from the raw travel of the pointer, as today. c) The interface thread alone; the app is only told where it ended. A larger exception to the rule that the app's state decides. (4) App code on the interface thread? a) Declared constraints only for now. JavaScript functions there are feasible (measured on Linux arm64 only) and are built when the first case needs them, likely reordering a list or the dock: about four weeks then. My pick. b) Build JavaScript functions right after the constraints: about four weeks. c) A second, embedded engine: five to six weeks. d) A restricted subset compiled to an expression tree: about five weeks. The constraints themselves are about two weeks to build. Fourteen cases are written out in kit/docs/proposals/drag-constraints.md (slider, split view, column resize and reorder, sheet heights, crop rectangle, dock reorder and others). (1: a a a a: all four as picked; build it; 2: I answer with four letters)
- 2026-12-23T07:07Z answered: option 1 (a a a a: all four as picked; build it)
- 2026-12-23T07:08Z The owner, 2026-12-23, in the task's answer: "a a a a: all four as picked; build it". Recorded as D233.
  - It is built in three steps, each landed on its own: the constraints in the core, Draggable with the slider on it, then the split view and the table's columns.
- 2026-12-23T07:09Z assigned: t135-draggable
- 2026-12-23T07:09Z started
- 2026-12-23T07:11Z Read the design, today's follow and its users; the first list of constraints (axis, step, stops, within) with signatures, seven corrections to the proposal and four questions sent to the coordinator.
  - No split view component exists in kit, so step 3's divider has nothing to sit on yet: asked.
  - Step 1 starts on kit/t135-constraints-core with the four constraints and the reconciliation; the questions hold up steps 2 and 3 only.
- 2026-12-23T07:14Z Step 1's code is on kit/t135-constraints-core at 01c6009a9: kit_core::drag (axis, step, stops, within; the reconciliation with a late app) and its tests. Not compiled yet: remote run 20261223-071441-290d is queued.
  - Also found: a stop measured from the pointer let go again once the pointer went well past the parent's edge (a collapsed pane would open); the pointer is now kept in the parent for that measure.
- 2026-12-23T07:15Z The coordinator accepted the four constraints with percentages and `from`; snapToEdges, "siblings" and minVisible wait until a drag asks for them.
  - Step 3 is the table's columns only. The slider gets one body on Draggable, always following. Its fill uses a sixth prop, drives={{ name, at }}, `at` being the value at rest.
  - A check for the fault in today's code (a second press before the release is answered sends the window back) is on kit/t135-draggable, to be run on main's code first.
- 2026-12-23T07:16Z Waiting on the build machine's queue: step 1's unit tests (remote run 20261223-071441-290d) are place 7 of 8 since 07:14Z. The code is not compiled until it runs.
  - The check on kit/t135-draggable (e806437f9) goes to the machine after it, one job at a time.
- 2026-12-23T07:39Z Step 1 verified on kit/t135-constraints-core at 01c6009a9, remote run 20261223-071441-290d (Linux arm64): kit-core's 207 tests pass, 20 of them new for the constraints and the late app, and follow's 6 unchanged.
  - Not run: x86_64, macOS, and any hosted workflow run. Nothing uses the module yet, so nothing drawn changes.
  - The second-press check is queued on main's code (kit/t135-draggable), where it should fail.
- 2026-12-23T07:39Z Step 1, the constraints and the late app, is read and accepted (01c6009a9). It is on both processors now in a joint run with T660, then lands.
- 2026-12-23T07:49Z Step 2's code is on kit/t135-draggable: Draggable in TSX over the core's constraints, the backend's part, the slider and the Materials desktop on it, and the follow prop removed, with drags.md rewritten and the proposal corrected.
  - Checked here: the type check of the kit is clean, and 13 Node tests pass (5 new for the handles and the answers, the reconciler's 3 for forgotten nodes, 5 for the component structure).
  - Not compiled yet: the Rust part waits for the build machine, where the second-press check on main's code is still in the line (one job at a time).
  - Two things go with follow: the Materials desktop's Dragging switch and the drag bench's --through-app, since nothing moves through the app alone any more.
- 2026-12-23T08:10Z The second-press check has not run yet: remote run 20261223-073858-aeb9 built main's code and then stopped at my own command, which imported the test file by a name that two files share. No check ran, so it says nothing about the code.
  - Queued again with the file loaded by its path: 20261223-081041-6d78, on the same commit (0722dc056).
  - Step 2 (kit/t135-draggable) is pushed and still uncompiled: it waits for step 1's landing, to merge main first, and for this run.
- 2026-12-23T08:18Z Step 2's first compile and the second-press check on main's code are one job now, on the coordinator's word: at 5a989e90e. It took the place of 20261223-081041-6d78, stopped while it waited.
  - It builds step 2, runs kit-core's and the Node tests, the Materials desktop, the screen corners and the components' main and desktop parts; then goes back to 0722dc056 for the second-press check.
- 2026-12-23T08:18Z Correction to the entry before: the joined job had not been started then. It is started now, as 20261223-081821-77e1.
- 2026-12-23T08:29Z Step 1, the rules of a drag in the core, is on main at f7017465; its 20 tests passed on both architectures in run 51278129413.
- 2026-12-23T08:30Z Step 1 is on main (f7017465), and main is merged into step 2's branch: kit/t135-draggable at 6b232d446. Conflicts only where both sides had added lines; main's step 1 was the same bytes as the branch's.
  - On the merged branch the type check is clean and the 13 Node tests pass.
  - The first compile and the second-press check (20261223-081821-77e1, on the commit before the merge) are third in the line.
- 2026-12-23T08:40Z Step 2 compiles, and its checks pass (remote run 20261223-081821-77e1, Linux arm64, 5a989e90e): kit-core's tests, 103 Node tests, every materials.*, slider.* and follow-slider.* check, the new press-on-track among them, and the screen corners.
  - Two looks.* checks failed, on main's code as well: my second-press check left the Messages window over the Files rows that they press. It puts the window back now.
  - The second-press check passed on main's code, where I expected it to fail. So the fault I read in the old code is not shown by a run yet. The check now judges every frame against every input of both presses, and runs again on both.
  - Next run: 20261223-084044-6fba, with main merged: the full set, the drags pinned at 2 and at 4 processors twice each, the old code with the new check, and pictures of the slider, the window frame and the Materials entries old against new.
- 2026-12-23T08:43Z Step 3 is written on kit/t135-adopt (5783c37b7), on top of step 2's branch, not compiled or run yet.
  - The table's column resizing uses Draggable. What is dragged is an element that draws nothing: its place along the header is the column's width, and its handle is the separator's grab zone.
  - The handles stay in the header cells. An element that stands for the width made moving them out unnecessary, so the header's elements and look are untouched.
  - Two new checks: the columns at the pointer with an app 40 ms late (header and rows together, no frame behind or going back), and Escape giving the width back.
  - It runs after step 2's job, one job at a time.
- 2026-12-23T09:08Z Run 20261223-084044-6fba (step 2 with main merged, 7dfeac129, Linux arm64): every materials.*, corners and desktop check passed on all processors and pinned at 2 and at 4, twice each, but my second-press check, which failed everywhere, on main's old code too.
  - That failure is the check's own. Moves that reach the window in one frame are merged, and it counted 39 inputs back into the drag before. It now reads the two presses themselves.
  - Withdrawn: the fault I reported in the old code (a second press sending the window back). No frame went back in either version. A window holds a press until the app has answered what came before it (T444), so the case does not come up. I had read follow.rs without that.
  - Two parts of the job said nothing: the pictures were not drawn, and one Files test (undecodable file names) failed on the machine's shared folder; it is given a folder of the container's own now.
  - While merging main I made one commit with conflict markers in changes.md. It was never pushed; I dropped it and merged again.
  - Next run: 20261223-090812-532a, both steps in one job (step 2 at ee12664b1, step 3 at b10b00f6e), pictures against the code before T135.
- 2026-12-23T10:16Z Run 20261223-090812-532a (both steps, Linux arm64) passed: step 2 at ee12664b1, step 3 at b10b00f6e, exit 0.
  - Step 2: kit-core's tests, 559 Node tests (the Files test on undecodable names too, given a folder of the container's own), every drag, slider, corners and desktop check, those pinned at 2 and at 4 processors twice each. The second-press check passes on step 2 and on the old code.
  - Step 3: the table's column checks on all processors and pinned at 2 and at 4, twice each. Its 98 pictures equal step 2's.
  - Not proof yet: step 3's late-app check passed on the old table as well. Its events paused 30 ms each, so the app always caught up. It sends them without the pause now.
  - Not explained yet: 8 pictures of the Materials entries differ from the code before T135. The slider's, the table's and the window frame's are the same.
  - main has changed the table and the backend since (T642, T530, T590). It is merged: step 2 at 830f9c447, step 3 at 9413ca927.
  - Next run: 20261223-101638-02c4, everything again, with the pictures against that same main.
- 2026-12-23T10:20Z The 8 Materials pictures that differed, looked at side by side in two hosted runs without step 2 (4d147b692, and 7aa89bf9e with main's sidebar fade).
  - 6 are main's change of the sidebars (9b02bc863, T539): the same boxes and pixel counts.
  - The other 2 are the desktop entry: T539's sidebar, and an area that ends where the "Dragging" switch did, which step 2 removes on purpose. Step 2's own picture is still to be looked at.
  - The coordinator started the full hosted run 51307388495 on kit/t135-adopt at 9413ca927; no push there meanwhile.
- 2026-12-23T10:39Z The hosted run 51307388495 on 9413ca927 has one failure so far, assistive.tree.tables: the stored tree lacks the button that the late-app check presses ("Slow Widths"). That one line is added, committed and not pushed: the push waits until behaviour-2 has ended and the job 20261223-101638-02c4 is read.
- 2026-12-23T10:48Z Hosted run 51307388495 on 9413ca927 ended: arm64 and macOS pass but for the stored tree's one line (fixed, not pushed yet), behaviour-2 included. x86_64 did not start because of that line.
  - The desktop entry, looked at with step 2 and without: every element is at the same place in both; the only one gone is the "Dragging" switch, removed on purpose.
  - The job 20261223-101638-02c4 is running now.
- 2026-12-23T11:00Z Ready for the joint run: kit/t135-adopt at 3606e7979, both steps, today's main merged, signed. Step 2 alone is 830f9c447, inside it.
  - Remote run 20261223-101638-02c4 passed (Linux arm64, step 3 at 9413ca927, step 2 at 830f9c447): kit-core's tests, 583 Node tests, every drag, slider, corners, desktop and table check; those of the drags and the table also pinned at 2 and at 4 processors, twice each.
  - The table's late-app check passes on the new table 5 times of 5, and fails on the table before step 3 (its columns up to 9 points behind the pointer in the frames printed).
  - Pictures against the main that was merged (f264bc542): 104 the same; the only 2 that differ are the desktop entry without its "Dragging" switch, and the slider's compare entry is gone. Step 3 changes none of 106.
  - Not run on 3606e7979 itself: anything but the type check and 10 Node tests. New in it since the run: the stored tree's line, and main's three commits of menus and checks, in files that T135 does not touch.
  - Not run at all: x86_64.
- 2026-12-23T11:52Z checked: A design for interface-thread drags read by the coordinator; then built: a dragged element is at the pointer's position in the first frame after the event, held by a check;
- 2026-12-23T11:52Z Landed on main at 30388d572, as sent: I compared every file with 3606e7979, and the five that others changed meanwhile hold the same change.
  - The second item is done: Draggable is at the pointer in the first frame after the event, held by materials.follow-first-frame, follow-slider.first-frame and table.resize.at-the-pointer-with-a-late-app; press, release, cancel and the final place have their checks.
  - Left, both on the owner's Mac:
  - the material's frame cost on the GPU painter while a window moves. The record that can tell drawing from waiting is built, but no reading of it from the Mac is in this log. The GPU version of keeping a still blur is a design in drags.md, not built;
  - the owner's word on the feel.
  - One drag of a window in the canvas's Materials desktop gives both: the feel, and the numbers read afterwards with the drags request.
  - Not in this task: the split view's divider, which needs a split view component and a task of its own; Draggable as an element in Rust, once crates/kit starts; snapToEdges, siblings and minVisible, when a drag asks for them.
- 2026-12-23T13:32Z blocked: Waiting for one drag of a window by the owner, on their next canvas; the code is on main. The follow-up is T822, after T817.
- 2026-12-29T23:51Z blocked: Waiting for the owner: one drag of a window in the canvas, to say that it feels right. The code is on main.
