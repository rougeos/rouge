---
id: T331
title: Scrolling: at an edge the stretch goes farther than a native Mac list's
status: done
owner: scroll edge agent
area: kit
created: 2026-12-21
updated: 2026-12-22T16:13Z
---

## Goal

The owner, 2026-12-21:

"I think out bounce scrolling, when at an edge, still allows us to go way farther than macOS."

Our scrolling is meant to be a native Mac list's (D62; kit/docs/scrolling.md), and the fixtures say the stretch under the fingers matches. The owner's hands say it does not, somewhere.

Find where: from the recordings of the owner's own gestures in the canvas (the gesture recorder has been on all day), which views and which kind of arrival at an edge go deeper than a native list would for the same input (a pull while at the edge; a flick whose glide reaches the edge; a view whose content fits and bounces all the same; a view that pans both ways; a second pull before the return has ended), and by how much.

Then make it match, and add the case to the fixtures so it stays matched.

## Choice

The stretch past an edge, after your remark that ours went farther than macOS.

It is fixed on main: on your recorded flicks the old setting went 7 to 12% deeper than a native list, and the new one matches it.

To try: Scrolling / "Glide and stretch". Flick hard toward the top several times, each flick while the last is still springing back. The switch "Lift past an edge" compares the two.

1. The native setting feels right: remove the switch
2. Still too far (say which view and which gesture)

Lean: 1

## Answer

- 2026-12-22T12:51Z option 1: The native setting feels right: remove the switch; Let's do that for now.

## Done when

- [x] From the owner's recordings: each arrival at an edge, its deepest stretch against what a native list gives for the same input, by kind of arrival and by view; the cases where ours is deeper named, with numbers
- [x] The cause of each (the stretch's formula, the glide's speed carried into the edge, the return's start, a view's length used for the limit, an axis)
- [x] The fix, with a fixture for each case that fails before and passes after, against the native list's recording
- [x] A switch in the canvas entry 'Glide and stretch' to compare before and after; the owner has tried it

## Log

- 2026-12-21T10:41Z started
- 2026-12-21T10:47Z Measured: every arrival at an edge in the owner's canvas recording of today (rec-79; rec-80 is empty so far).
  - Only the canvas's sidebar was recorded (its frames); no 'Glide and stretch' list was open, the stage's offsets are not recorded. The sidebar's visible height, fitted from its held pulls: 995 pt (max error 0.03 pt).
  - 4 arrivals, all at the sidebar's top: a glide into the top at about 2,000 pt/s (18.5 pt deep; a native list gives 0.009 u, 18: the same); a slow pull (4.4 pt); and, just before the remark, ten fast flicks at the top, each started while the last one was still returning and lifted past the edge at 6,000 to 20,000 pt/s (the cap): 62, 94, 112, 107, 140, 142, 251, 148, 273, 278 pt deep.
  - The depth comes after the lift: the return's speed term, (s0 + 0.31 u t) e^(-12.5 t) with u the finger's speed, adds up to 130 pt to the stretch under the fingers.
  - Native, for the same input: the owner's own recordings on a native list (2026-12-16 and 17, 480 pt tall, height checked from its knob on 1,192 frames) hold 38 lifts past the top of the same kind, up to 244 pt deep. Replayed through a model of our physics (which reproduces the owner's sidebar frames within 2 pt at every peak), ours is deeper on 37 of them: median 1.09 times the native peak (p10 1.02, p90 1.14).
  - Fitted on those native returns, the native list's speed term is 0.82 to 0.89 of ours at every speed (1,100 to 20,000 pt/s), a constant factor: about 0.27 in place of 0.31.
  - Table, the owner's ten flicks, ours (recorded) / native (that fit, the sidebar's height) / ratio: 62/55/1.12, 94/84/1.12, 112/102/1.11, 107/95/1.12, 140/125/1.12, 142/130/1.09, 251/231/1.09, 148/135/1.10, 273/257/1.07, 278/260/1.07.
  - So by these numbers ours goes 7 to 12% farther on the owner's gesture, not 'way' farther; the native list on the owner's own fingers went to 244 pt with the same flicks.
- 2026-12-21T10:48Z Correction to the count above: 37 native lifts past the top (one of the 38 lifted inside the content); ours deeper on 36, median 1.09 (p10 1.06, p90 1.14, from 0.99 to 1.16).
- 2026-12-21T10:49Z The coordinator, on the first table: 7 to 12% deeper on the recorded flicks is a real difference and is fixed (the return's speed term, 0.31 to about 0.27, the old value on a switch), but it does not explain 'way farther'. Asked of the agent before the search is closed: what proves the carry from a 480 pt native list to a 995 pt view; what a native list does when its content fits, against ours in the Tasks app (not recorded; the most likely place); and the lift during a return, flick by flick.
- 2026-12-21T10:51Z The coordinator's three questions, answered from the evidence in the tree.
  - 1. The height. What carries the native column from the 480 pt reference to the sidebar's 995 pt: the stretch under the fingers is H x (1 - 1/(1 + 0.075 x / H)) with H the view's visible length, read from the system's code and checked on 59 held pulls at 300, 600 and 900 pt (macos-scrolling-values.md 2.1; 995 is 10% past the tallest checked); the return (s0 + 0.31 u t) e^(-t / 0.08 s) was read from AppKit's own function and called in-process: no length in it.
  - Not proven: the factor 0.88 on the return's speed term is fitted at 480 pt only. Its cause is not in the code reading; carrying it to 995 pt rests on that reading (no length in the return), so the native column of the table above is the model at the sidebar's height, not a recording.
  - A native list as tall as the sidebar can be had today with the reference app itself (akref takes any size; open-appkit-ref only copies the canvas list's size). Steps are in the next entry.
  - 2. A view whose content fits (the Tasks app's sidebar and list, T267). Native, measured in the macOS test VM (T018, scripted events, AppKit's default elasticity): a five-row list in a 600 pt view pulled 150 pt stretched 12 pt down and 15 up, about the same as a long list's end (the formula gives 11). Ours for the same pull: 11.0 both ways. So native does stretch when its content fits; there is no measurement that it stretches less.
  - Not measured natively: a flick in a view whose content fits, and anything under a real trackpad there. By the code reading the return is the same function; ours treats it as any end (the view's own length, the same return). For a 300 pt flick at 3,000 pt/s in a 700 pt view, our model gives 36.7 pt today, 33.6 with the native fit.
  - 3. Lifts during a return. The native recordings hold 24 flicks of the same kind (each begun while the last was returning, no pause). Seeded where native drew the touch, ours is within a point of native under the fingers (median +0.4 pt), so the catch matches; after the lift ours is deeper (peak median 1.07, 1.00 to 1.13) and with the fitted carry within a point (median +0.4 pt, peak 0.98). The T098 difference (native deeper after a lift that follows a pause) does not arise here: these lifts are at 6,000 to 20,000 pt/s.
  - So the ten flicks say the same as the fresh pulls: only the speed carried into the return after a lift past the edge differs.
- 2026-12-21T10:51Z Steps for a native list as tall as the canvas's sidebar (for the owner, on the Mac, from the repository's root):
  - kit/apps/canvas/dev/open-appkit-ref (builds the reference app if its source changed), then kit/apps/canvas/dev/open-appkit-ref --stop
  - build/kit-mac/akref build/scroll/appkit-ref-tall-$(date +%Y%m%d-%H%M%S).jsonl --rows 300 --w 260 --h 995 --x 60 --y 40 --seconds 3600 --font 12 --title 'AppKit list' --beside &
  - At its top, the same flicks as on the sidebar: about ten fast flicks towards the top, each while the last is still springing back. Then close its window.
  - The recording lands in build/scroll/ and is read with the tool this task adds (kit/tests/bench/scroll_edge_lifts.py, on the branch).
- 2026-12-21T10:55Z Cause: the return after fingers lift past an edge carries 0.31 of their speed, the same carry as a glide that reaches an edge (the renderer's rebound_carry, in rebound_entry, used by both).
  - A native list carries 0.88 of that for a lift (0.273): fitted over whole returns of its 37 lifts past the top (median rms 1.2 pt against 6.1 with 0.31; deepest stretch a median 1.00 of native against 1.09).
  - A glide into an edge keeps 0.31 (T220 measured 0.009 u native against 0.00912 u ours), so the two need separate values: a renderer change.
  - Fix: a field lift_carry in the renderer's physics, 0.273 in the native list's preset, used only where fingers lift past an edge (lift_speed: one-way lists, free panning, a caught return). Written as kit/patches/rune/proposed/scroll-lift-carry.patch (two files, against the current pin) for the coordinator to push.
  - Kit side, on kit/t331-scroll-edge: core LiftReturn (native, the default; earlier, 0.31), the request {op: lift-return}, the backend's with_lift, scroll_trace's SCROLL_LIFT and LIFT_CARRY, and a switch 'Lift past an edge' in the canvas entry 'Glide and stretch'.
  - Fixture: tests/data/scroll-edge/native-lifts.json (34 lifts in 10 runs from the native recordings, numbers only, made by tests/bench/scroll_edge_lifts.py); check scroll.edge.lifts in the mac-list group (tests/lib/scroll_edge.py), and scroll.edge.lifts.earlier for the switch's other side.
  - Commit 76f6725e (fixture and check only) is pushed; its run on the remote build machine shows the check before the fix.
- 2026-12-21T10:56Z Pushed kit/t331-scroll-edge (no workflow run yet: the kit side needs the renderer patch in the pin).
  - 76f6725e: the fixture and check; 93fedb29: the proposed renderer patch and its note; c20784d5: the switch, the backend, scroll_trace, the canvas entry and the docs (scrolling.md 'A lift past an end', macos-scrolling-values.md, backend.md, protocol.md).
  - Waiting on the coordinator to push the renderer patch to the fork; the remote build machine's two slots were busy, so the 'before' run is queued there (not waited on).
- 2026-12-21T10:58Z The coordinator read the renderer patch (a new lift_carry beside rebound_carry; 0.273 in the native preset only, for a lift still pulling away from the content; every other preset unchanged) and pushed it to the fork in two commits, the second being the agent's revision that arrived during the push: d4eb1a3f on patched, tag pin-2026-12-21h. The agent moves the pin on its branch and runs the workflow.
- 2026-12-21T10:58Z Before the fix, on the remote build machine (76f6725e, the old pin): scroll.edge.lifts FAILS as it should.
  - 34 lifts: deepest stretch ours over native median 1.083 (1.006 to 1.142); run rms median 2.57 pt, worst 9.02.
  - The coordinator pushed the renderer patch: d4eb1a3f (tag pin-2026-12-21h, the outward-only revision) on 7a0aeb0b (pin-2026-12-21g, the first version). The branch pins d4eb1a3f (bce792b7); the proposed file is removed and the patch's note says what is in the pin.
- 2026-12-21T10:59Z checked: From the owner's recordings: each arrival at an edge, its deepest stretch against what a native list gives for the same input, by kind of arrival and by view; the cases where ours is deeper named, with numbers
- 2026-12-21T10:59Z checked: The cause of each (the stretch's formula, the glide's speed carried into the edge, the return's start, a view's length used for the limit, an axis)
- 2026-12-21T11:04Z After the fix, on the remote build machine (bce792b7, pin d4eb1a3f): 75 PASS, 0 FAIL; the only KNOWN is T098's regrab-bounce, as on main.
  - scroll.edge.lifts PASS: 34 lifts, deepest stretch ours over native median 0.984 (0.915 to 1.039); run rms median 1.31 pt, worst 5.42 (before: 1.083, 2.57, 9.02).
  - scroll.edge.lifts.earlier PASS: the switch's other side still gives 1.083.
  - Unchanged and passing: scroll-replay (glide-into-top, native-flicks), mac-list (pulls, returns, into-top 22.39 against 22.39, drawn in the canvas), pan-both, scroll.same.*, pan.fits.*; kit-core's protocol tests; the workspace typecheck.
  - Workflow run started on the branch with the macOS job (kit/tests/tools/ci macos).
- 2026-12-21T11:04Z checked: The fix, with a fixture for each case that fails before and passes after, against the native list's recording
- 2026-12-21T11:41Z Workflow run 50786462531 on 856f8b0a (arm64, x86_64, macOS): every job green.
  - scroll.edge.lifts PASS on both architectures (median 0.984, 0.915 to 1.039); scroll.edge.lifts.earlier PASS.
  - UNJUDGED lines, none about scrolling: canvas.switch on x86_64 (a runner 1.59 times slower than its reference), and painter and shape (skipped: no compositor on a branch run without the painter's files).
  - Left for the coordinator: landing, the Mac module rebuilt on the new pin, and the owner trying the switch (the fourth Done when item).
- 2026-12-21T11:48Z Landed on main (899e233d), run 50786462531 read by the coordinator (every job green on arm64, x86_64 and macOS) and the code read. The main checkout's module is rebuilt on the new pin (277 s) and the owner's canvas swapped onto it; an off-screen render of 'Glide and stretch' from main draws the new 'Lift past an edge' switch (looked at). Left: the owner tries it.
- 2026-12-21T11:48Z checked: From the owner's recordings: each arrival at an edge, its deepest stretch against what a native list gives for the same input, by kind of arrival and by view; the cases where ours is deeper named, with numbers
- 2026-12-22T00:23Z asked: The stretch past an edge, after your remark that ours went farther than macOS. It is fixed on main: on your recorded flicks the old setting went 7 to 12% deeper than a native list, and the new one matches it. To try: Scrolling / "Glide and stretch". Flick hard toward the top several times, each flick while the last is still springing back. The switch "Lift past an edge" compares the two. (1: The native setting feels right: remove the switch; 2: Still too far (say which view and which gesture))
- 2026-12-22T12:51Z answered: option 1 (The native setting feels right: remove the switch); Let's do that for now.
- 2026-12-22T12:51Z The owner answered, 2026-12-22T12:51Z: "The native setting feels right: remove the switch; Let's do that for now."
  - So the stretch that matches a native list stays as the one behaviour, and the switch 'Lift past an edge' goes from the entry with the older setting's code behind it. Given to the scroll agent, after the scroll curve's default.
- 2026-12-22T12:58Z The scroll agent, at the kit coordinator's word after the owner's answer: the switch removed on kit/t331-remove-switch (c8ec4027).
  - Gone: the canvas entry's 'Lift past an edge' radio and its paragraph; the request {op: lift-return}; core LiftReturn; the backend's with_lift and set_lift_return; scroll_trace's SCROLL_LIFT.
  - A native list's return is the only one: the renderer's APPKIT_NATIVE preset already carries 0.273, which with_lift set again. No value changes.
  - Fixtures: native-lifts.json and scroll.edge.lifts stay. scroll.edge.lifts.earlier went: it only proved the old setting. LIFT_CARRY stays in scroll_trace, as a plain physics override like REBOUND_CARRY.
  - changes.md gets a Note: request() is public, so an app could have sent lift-return; none in the repository did.
  - Core protocol tests 10 of 10 on the build machine. Pushed with [x86_64].
- 2026-12-22T13:26Z Run 51063489582 on c8ec4027: arm64 all green; macOS and compositor green.
  - The scroll, bounce, flick and mac-list lines match main's latest run except for timing and the removed check. scroll.edge.lifts gives the same numbers (median 0.984).
  - x86_64 built, then its six test jobs were cancelled at about 7m45s, not by this branch. The coordinator is asked.
- 2026-12-22T15:02Z Main merged into kit/t331-remove-switch, at the coordinator's request (one changes.md conflict, both entries kept; no code change meets main's). It is not pushed to the branch while run 51063489582's second attempt is queued.
  - The merged head ca691138, on the remote machine: build and type check pass, conformance scroll groups 107 PASS, behaviour flick, hold, scroll-points and autocorrect 37 PASS, nothing failed (runs 20261222-145209-afda and 20261222-145931-6a25).
- 2026-12-22T15:10Z Run 51063489582, attempt 2: x86_64 green, nothing failed.
  - behaviour-2 left 10 parts unjudged on x86_64: those jobs have no compositor.
  - The merged head ca691138 is pushed to kit/t331-remove-switch with [skip ci], for the coordinator to land.
- 2026-12-22T15:11Z Landed on main as 995c46ae (the merged head ca691138): main gained exactly the branch's 14 files, and kept the list fix that landed before it.
  - Read by the coordinator: the branch's run 51063489582 on c8ec4027, green on arm64, x86_64 (second attempt) and macOS; arm64's second behaviour shard 350 PASS with flick 12 and hold 6, none failed or unjudged; x86_64 as the agent listed (2,493 PASS, no FAIL; 10 unjudged, the parts that need our compositor's binary, which x86_64 never gets). The remote proof of the merged head: the build, the type check, conformance 107 PASS, behaviour 37 PASS, no failure.
  - The landing commit starts no run: the day's next landing starts one on main for the lot (T492).
- 2026-12-22T16:13Z checked: A switch in the canvas entry 'Glide and stretch' to compare before and after; the owner has tried it
- 2026-12-22T16:13Z done

## Result

The stretch at an edge matches a native list's for the recorded arrivals, with a fixture for each case; the owner tried the compare switch and chose the native setting ("The native setting feels right: remove the switch; Let's do that for now."), so the switch is removed. On main as 995c46ae. Main's kit run 51094405084 on d33469c7 read by the coordinator: every job green on arm64, x86_64 and macOS; per job no FAIL and nothing unjudged on arm64 (on x86_64 the parts that need our compositor are not judged, by design: the compositor is built for arm64 only). Main's two desktop runs (51094405002, 51094517999) green, no FAIL.
