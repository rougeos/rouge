---
id: T369
title: Scrolling on our desktop: the distance for a finger's travel (too sensitive on the first hardware run)
status: in-progress
owner: coordinator
area: kit
created: 2026-12-21
updated: 2026-12-27T21:40Z
blocked: The owner's trial of the scroll curve on the laptop, which has had a desktop with the repair since b6fe0bf4.
---

## Goal

The first stage of the trackpad work (T271, D200: the compositor owns trackpad feel and scrolling for every app, at the level of macOS or better), started by what was felt on the first run on real hardware.

Relayed by the Mac hardware's coordinator on 2026-12-21 as the owner's words, after scrolling in our apps on an Apple Silicon laptop running our image (a message between agents, not said to this coordinator directly):

"Also, the scrolling feels way too sensitive. I'm not sure why it feels so different compared to when things run on mac."

What is known: our compositor forwards the input library's finger scroll amounts to apps unchanged, as points. Our apps' scrolling was fitted on macOS, where the amounts an app receives are already scaled and accelerated by the system. So the same finger travel gives a different distance on our desktop. The open question Q97 foresaw a difference in the other direction (shorter glides); the size of the raw amounts was never measured.

This stage: measure what a finger's travel gives on each system, then give the compositor the mapping from a finger's movement to scroll distance, adjustable on a running session so that the owner can settle the feel on the hardware itself. The glide after the fingers lift, gestures and palm rejection for other toolkits are later stages of T271.

## Done when

- [ ] Measured on the hardware, with the Mac coordinator: scroll amount per millimeter of finger travel as the compositor receives it, at slow, medium and fast strokes; and what our apps do with it (any factor in the framework's Linux path)
- [ ] The same for macOS as far as it can be had without the owner's time: from our recordings of the owner's own strokes, and what is public about the system's scaling; what cannot be known without a measurement on a Mac is said
- [x] In the compositor: finger scrolling goes through one mapping (distance from physical travel and speed), with its parameters changeable on a running session by one short command; unit checks of the mapping; a wheel is untouched
- [ ] A first default, with the reasoning; the owner has tried it on the hardware and said what to change (a design round on the machine)
- [ ] D200's record and Q97 updated by the coordinator; landed on main

## Log

- 2026-12-21T23:59Z started
- 2026-12-22T00:02Z Suspect (b) is real by reading the renderer at our pin.
  - Every finger or continuous scroll value from the compositor is multiplied by 12 before our scroll code sees it, as points: the vendored windowing library's Wayland pointer (a constant of 120/10, after a browser's wheel units) and the same constant in the renderer's layer-shell path.
  - A Wayland axis value is already in surface points, which other toolkits take one for one. So every finger scroll in our apps on our desktop is 12 times what the compositor sent.
  - Suspect (a), the display scale: ruled out by reading. The delta is multiplied by the window's scale and divided by the same scale before the scroll code. The check covers scale 1 and 2 anyway.
  - Next: a test-only scroll command in the compositor's control socket and a check under the headless compositor that fails today. Told the coordinator, and asked how the renderer fix lands (a commit on our fork and a pin move).
- 2026-12-22T00:03Z Asked the Mac coordinator for one recording on the hardware (five minutes): the input library's scroll amounts for two-finger strokes over a measured distance, slow, medium and fast. Raw trace to stay untracked. Waiting at most 20 minutes for it, working on the check meanwhile.
- 2026-12-22T00:03Z Found by the agent within minutes, by reading (the check that proves it is being written): the renderer multiplies every finger scroll amount it receives from the compositor by 12 before our scroll code sees it (a constant copied from a browser's wheel handling, in the window path and in the shell-surface path). The compositor's amounts are already in points, which other toolkits take as they are. So every finger scroll on our desktop went 12 times as far as sent. The display scale is ruled out as a cause (multiplied and divided by the same factor).
  - The fix is a change to our renderer fork (the factor becomes 1 for a finger; a wheel untouched), pushed by the coordinator from the agent's patch after its check is seen to fail. Any further gain or curve then lives in the compositor.
- 2026-12-22T00:11Z Measured on the hardware (with the Mac coordinator; raw traces untracked): what the input library reports to the compositor for two-finger scrolling, against the fingers' travel read from the touch sensor at the same time.
  - 17 vertical strokes, 9 to 38 mm, at 9 to 690 mm/s.
  - About 10.5 units per millimeter of travel, the same at every speed: median 10.4 at under 20 mm/s, 10.6 at 20 to 50, 10.8 at 50 to 100, 11.0 at 100 to 200 (the few faster windows scatter, 8 to 12, from sampling). So no acceleration: a constant gain.
  - The first 1.3 to 1.8 mm of each stroke give nothing (the library's start threshold).
  - Our compositor passes these on unchanged, and the renderer multiplies them by 12: about 126 points of scrolling per millimeter of finger travel in our apps. A 25 mm stroke moved about 3,000 points.
  - The owner, relayed the same evening: "Even slow strokes moved way too much content at once."
- 2026-12-22T00:15Z Commit 98941165 on kit/t369-scroll-distance: the check and the patch.
  - The compositor has one way in for a scroll (desktop/compositor/src/scroll.rs), used by the input library's events and by a test-only control command, test_scroll. That command answers only on the headless backend started with the test-input switch, as the other test inputs.
  - The check scroll-points (behaviour shard 2, under our compositor, scale 1 and 2): 8 finger amounts of 6 points, a rest, the stop; the list must move 48 points. A wheel click must move 120 (today's line).
  - Validated on the remote machine through the session's virtual pointer, same app and same reading: 48 sent, 576 moved (12 times); the reading works.
  - The renderer's fix as a patch file for the coordinator to commit on the fork: kit/patches/rune/proposed/finger-scroll-points.patch (both paths; the vendored library's patch record kept so its script remakes the same tree).
  - Pushed without skip to get the run that shows the check failing at today's pin.
- 2026-12-22T00:16Z The fix is on the fork: patched at 8a60ba7f, tag pin-2026-12-22a (the agent's patch, read by the coordinator: the factor 12 becomes 1 in the window path and the shell-surface path, the vendored library's patch record changed to match, two unit tests' literals; a wheel untouched).
  - The check is the behaviour part scroll-points in shard 2: 48 points sent as finger amounts at scale 1 and 2 must move a list 48; today it moves 576 (seen on the remote machine). A wheel click must move 120, as today.
  - Measured on the hardware with the Mac coordinator: the input library gives about 10.5 units a millimeter of finger travel, the same at every speed. So apps were getting about 126 points a millimeter.
  - A consequence to handle at the pin move: the checks that drive fingers through the session's virtual pointer were all getting 12 times their numbers.
- 2026-12-22T00:18Z macOS, without the owner's time.
  - The owner's strokes in our apps on macOS (3,288 in the recordings): about 140 points a stroke at the median, nearly the same at every duration (146 under 0.08 s, 133 at 0.4 to 0.8 s).
  - Sent the coordinator the proposal for the mapping (a gain and a half-speed, out = amount x gain x v / (v + v_half)); building it after 15 minutes unless told otherwise.
- 2026-12-22T00:21Z The coordinator took two lines out of the entry of 00:18Z before the board was committed: they held observations of another system's own internals, which do not belong in a public file, and which are not used (the owner's direction on T271 is clean room: values from behavior observed from outside).
  - The agent deleted its untracked copy and used none of it: the built-in default is linear, the values to try are a plain grid, and the owner's hand on the hardware settles them.
- 2026-12-22T00:23Z Change of plan, from the coordinator: the mapping's values come from behavior seen from outside only (our own recordings of what our apps received, the Linux measurement, public documents, the owner's trial), never from the system's own tables.
  - The data read from the Mac's system properties is deleted, unused; my entry above that describes it is for the coordinator to take out.
  - The built-in default is linear: gain 1, v_half 0, exactly the points the input library gives.
  - Damping slow strokes is a hypothesis from the owner's remark ("even slow strokes moved way too much"), to be tried on the hardware with a plain grid: v_half 0, 60, 130, 300 at gain 1; gain 0.5, 0.7, 1 linear.
  - Built (not yet committed): the mapping in the compositor's scroll.rs (gain x v / (v + v_half), finger source only), the control socket's scrolling and set_scrolling, unit checks of the function and the speed window, and a headless check step, scrolling.
- 2026-12-22T00:31Z Commit d5a06dc6: the mapping in the compositor (scroll.rs), the control socket's scrolling and set_scrolling, and the headless check's scrolling step.
  - Checked on a build machine: unit tests (9) and clippy clean; the headless check's scrolling step passes (17 checks, pixman).
  - Its push also carried the patch file's move, which started a kit run and cancelled the one that was to show scroll-points failing at the old pin (50933139061). The new run, 50935670382, is at the same pin. desktop run: 50935670381.
- 2026-12-22T00:38Z The check seen to fail at the old pin (922c13dc), by the workflow's own script in its container on the remote machine, run 20261222-003742-75e0: scroll.points.1x.finger and .2x.finger moved 576 points for 48 sent (12 times); both wheel lines passed (120 a click).
  - Commit e8bc1b4d pushed: the renderer's pin moves to 8a60ba7f (the fork's tag pin-2026-12-22a, the patch exactly), the patch is carried in kit/patches/rune with its record.
- 2026-12-22T00:39Z The check seen to fail at today's pin, by the workflow's own script in its container on the build machine, against our compositor: 48 points of finger scroll moved the list 576 at scale 1 and at scale 2; a wheel click moved 120, as it must.
  - The pin move to the fork's 8a60ba7f is pushed (e8bc1b4d on kit/t369-scroll-distance), with the compositor's mapping (linear by default, a gain and a speed term adjustable on the control socket). Its run is the one the coordinator lands on.
- 2026-12-22T00:53Z The pin move's run shows what was foreseen: the conformance checks that drive two fingers through the compositor (the scroll bar's shrink past an end, the bounce of a short list) now send a twelfth of what they sent, and fall under their thresholds; everything else passed on the port's run, the new scroll-points check included.
  - Ruled by the coordinator: each check keeps its meaning by sending 12 times its old amounts, written as real distances, and no threshold is loosened. Changed once, on this branch, for every finger-driven check; the renderer update's branch merges it.
- 2026-12-22T00:56Z The coordinator's ruling: the checks that drive two fingers through the session's virtual pointer send 12 times what they sent, written as real distances at each caller, no threshold moved.
  - Changed from the list of callers (commit e15381ce, not pushed yet): scroll_bar.py, mac_list.py, list_checks.py, canvas_checks.py, the components' lists.py and blur.py, the canvas's pan.py, the lists and threads benches; vinput's help says points.
  - Running them on the remote machine at pin 8a60ba7f before the push (run 20261222-005609-99d9, from a scratch copy that starts no workflow).
- 2026-12-22T01:10Z Commit e15381ce pushed: the finger-driven checks send 12 times what they sent.
  - At pin 8a60ba7f before the change (run 50936933338), four conformance checks failed: scroll-bar.shrinks-past-an-end.bar-long.top and .bottom (no shrink), bounce.always and bounce.always.lists (deepest 5.9 points); all behaviour shards passed.
  - After the change, on the remote machine (run 20261222-005637-a46e): 227 checks pass, none fail; the four again shrink (8 frames) and stretch 60.2 points.
  - The desktop run for the mapping (50935670381) is green.
- 2026-12-22T01:15Z Merged main into the branch (debf9f44), as the coordinator asked before landing: the scroll step kept beside main's split of the compositor check (with a time for it), the scroll-points part beside main's template part.
  - Checked on a build machine: compositor build, unit tests, clippy, and the headless check's cursors, scrolling and pieces steps on both renderers.
  - Runs: kit 50942717880, desktop 50942717909.
- 2026-12-22T01:23Z Desktop run 50942717909: one timing check failed in a part that does not run the scroll step (gles layer_first, a first frame in 70 ms where it asks 50); the failed job is rerun.
- 2026-12-22T01:23Z The merged head's compositor run (50942717909): parts 1, 3 and 4 green; part 2 failed one timing check that the branch does not touch (the first frame of a background on the GPU renderer, 70 ms against a 50 ms bound). The same check had failed once before the split into parts. The failed job is run again; the check itself goes to the desktop checks agent, to be given an honest form, not a larger bound.
- 2026-12-22T01:33Z Kit run 50942717880 green on arm64. The desktop run's part 2 failed the same timing check again on the rerun: with the scroll step added, the check's split into four parts puts the OpenGL layer_first step first after its warm-up, and its first frame takes about 70 ms where it asks 50. Not in this change's step; put to the coordinator.
- 2026-12-22T01:34Z The compositor run's one failure is not chance: it failed again on a second run of the same job, the same check (68 ms against 50). The new scroll step changed how the check's steps are shared between the four parts, and the first-frame check of a layer surface now comes first on the GPU renderer in its part, where the warm-up added with the four parts does not cover it. Any new step could have brought it out. The coordinator's ruling: fixed where it belongs (the check's warm-up, by the desktop checks agent, on its own branch, landed first), not hidden by nudging the split from this branch, and not landed on as a known failure. This branch then merges main once more. Its kit run (50942717880) is green on every arm64 job; x86_64 is finishing.
- 2026-12-22T01:39Z Kit run 50942717880 (debf9f44) is green on both architectures. Waiting on the fix of the compositor check's warm-up (another agent's) before merging main again for the landing run; the coordinator said to change nothing meanwhile.
- 2026-12-22T02:05Z On main (80e6e928, from 9a4dfdca). Read by the coordinator: the compositor run on that head, green on its four parts; the kit run on the previous head, green on both architectures (only the workflow, its tool and its doc changed under kit's paths since). The play image's pins move to this commit next; the owner settles the feel on the laptop from the control socket's two values.
- 2026-12-22T02:05Z checked: In the compositor: finger scrolling goes through one mapping (distance from physical travel and speed), with its parameters changeable on a running session by one short command; unit checks of the mapping; a wheel is untouched
- 2026-12-22T02:06Z Main merged again after the check's warm-up fix: head 9a4dfdca. Desktop run 50948564854 green on all four parts; with kit run 50942717880 (green on both architectures, the same kit tree), the branch is ready for the coordinator to land.
- 2026-12-22T02:31Z The scroll fix landed on main (80e6e928) and the touchpad settings too (439a132f). The two trial messages for the hardware (defaults first; then a grid of six values: gain 1, 0.7, 0.5 linear, and v_half 60, 130, 300 at gain 1) are with the coordinator, to go to the Mac coordinator when an image holding both reaches the laptop.
- 2026-12-22T02:32Z The two trial messages for the laptop are written by the trackpad agent and held by the coordinator (kept outside tracked files): first the defaults alone (is two-finger scrolling sane at slow, medium and flick; does a tap click; the direction), then a grid of six scroll settings changed on the running session, one at a time. They go to the Mac coordinator when an image whose pin holds the touchpad settings is on the laptop.
- 2026-12-22T02:32Z The agent's final report is in; the scrolling notes in kit/docs no longer suggest another system's tables as a starting point (3fea3a10). Not run: the two benches changed to the new distances. Open with the owner: the scratch branch kit/t369-scratch (unmerged, so not deleted without their word).
- 2026-12-22T03:34Z The owner asked the Mac coordinator when the scroll and tap fixes reach the laptop (relayed, 2026-12-22T03:33Z). Through the image it is about two hours after the pin's commit is named. For tonight the Mac coordinator starts a trial compositor at c4222a49 on the running laptop, nothing written to the image.
  - Said to it by the coordinator: the 12-times factor in our apps is in the framework's renderer, inside each app, so a new compositor alone does not change the distance in our apps. For the trial the compositor's mapping is set to one twelfth on the running session, which cancels it for our apps (and makes other toolkits' apps too slow, for the trial only).
  - The pin's commit is named as soon as the demo's field is on main; the rounded corners are in it only if they are green by then.
- 2026-12-22T03:42Z The trial on the laptop, relayed by the Mac coordinator (2026-12-22T03:41Z): a trial compositor at c4222a49, started for the session only, with tap to click, tap-and-drag, natural scrolling and disable-while-typing active, and the mapping at one twelfth (the flat line, preset A) to cancel the factor still in the laptop's apps.
  - The owner's words on A, as relayed: "(It's already MUCH better than before)".
  - The owner then asked which preset is closest to macOS. Answered: none is known to be (macOS's curve was not measured against finger travel, and nothing is taken from its tables); what is known from outside is that it scrolls less than the finger when slow and more when fast. Order to try: E, then E with 1.3 times the gain, then F with 1.6 times, then D.
- 2026-12-22T03:46Z The owner's words on preset E (slow strokes damped), relayed by the Mac coordinator, 2026-12-22T03:45Z: "Scrolling slow feels good. Scrolling with fast flicks feels WAY slower than macOS. We must be missing something. Work together with the kit agent to understand." The flick is task T404; two settings that rise across the whole range of finger speeds were given for an immediate trial.
- 2026-12-22T05:26Z Waiting, not stalled: the fault behind the fast flicks was found and fixed under T404 (on main at 8af969d2 since 2026-12-22). What is left here is the owner's trial of the curve on the laptop, which waits for the laptop's image to hold that pin: the image run is in progress, and the OS coordinator merges it about 06:15 UTC if green.
- 2026-12-22T07:06Z assigned: coordinator
- 2026-12-22T07:06Z The trackpad agent has finished its part and stopped; the task is the coordinator's from here.
  - What is left is the owner's trial on the laptop: the scroll curve and its one command are ready (in T404's log), and are sent to the owner when the laptop's image holds a desktop pin with the scroll-time fix (8af969d2 or later; the next one is the pin with the resume fix, aa58988a).
  - Nothing is being worked on here until then.
- 2026-12-22T07:06Z blocked: the laptop's image holding a desktop pin with the scroll-time fix; then the owner's trial of the curve
- 2026-12-22T07:06Z blocked: the laptop's image holding a desktop pin with the scroll-time fix; then the owner's trial of the curve
- 2026-12-27T21:40Z blocked: The owner's trial of the scroll curve on the laptop, which has had a desktop with the repair since b6fe0bf4.
