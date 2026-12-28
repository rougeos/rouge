---
id: T449
title: Scrolling: fingers resting on the trackpad stop a glide at once
status: in-progress
owner: scroll agent
area: kit
created: 2026-12-22
updated: 2026-12-27T21:40Z
blocked: The owner's trial on the laptop, and the stop time measured there. The code is on main (3f53d06b).
---

## Goal

The owner, 2026-12-21, using the desktop on the laptop (relayed by the Mac hardware's coordinator, a message between agents):

"The scroll logic is better, but one thing doesn't feel right [on the laptop]: when stopping the scroll by bringing my fingers down on the trackpad after a flick, it should stop instantly. Please study the macOS behavior."

On macOS, two fingers touching the trackpad during a glide end it at once, before any movement (kit/docs/scrolling.md already describes it). On our desktop nothing tells the app that fingers have touched until they move: the compositor drops the touchpad's hold events, and the renderer's Wayland seat does not listen for them.

Wanted: fingers resting on the trackpad stop a glide at once on our desktop, through the standard hold gesture of the pointer-gestures protocol, so that it also works under other compositors that offer it.

## Done when

- [x] The compositor offers the pointer-gestures protocol's hold to the surface under the pointer and forwards the touchpad's hold begin and end; a check under the headless compositor sees them arrive.
- [x] The renderer's Wayland seat hears a hold and the framework stops a glide in range at once (a return past an edge is left alone, one finger does nothing, as on macOS); a behaviour check with real protocol input, seen to fail first.
- [ ] Measured: the time from fingers down to the glide's stop on the laptop, with the Mac hardware's coordinator; the number recorded here.
- [x] Read by both outside readers before it merges (a new thing a client can learn from the compositor).
- [ ] The owner has tried it on the laptop; their words recorded here. Checked by the coordinator and on main.

## Log

- 2026-12-22T07:46Z started
- 2026-12-22T07:50Z Design sent to the coordinator. The path:
  - The compositor offers the pointer-gestures protocol's hold (Smithay's own support, version 3) and forwards the input library's hold begin and end to the surface under the pointer.
  - The renderer's Wayland seat turns a two-finger hold into the same zero-movement scroll begin that macOS's may-begin already becomes, so one existing place in the scroll physics stops the glide. One finger does nothing.
  - Open for the coordinator: whether a hold during a return past an end holds the stretch (this mapping, as a macOS touch does in our framework today) or lets the return go on (a larger renderer patch).
  - macOS's momentum end does not reach this path today (our backend drops it); proposed as its own task.
- 2026-12-22T07:51Z Measured by the Mac hardware's coordinator against the image's input library on an emulated touchpad (its message, 2026-12-22T07:49Z): the hold begins 40 to 45 ms after two fingers are down, the same with tap to click on or off, right after a flick, and with fingers landing 20 ms apart.
  - That is under the 50 ms bar the coordinator set, so the standard hold gesture is the path.
  - The library also begins a hold with one finger: the stop takes two or more fingers only.
  - Not yet measured on the laptop's real touchpad.
- 2026-12-22T07:51Z The design, from the scroll agent, accepted by the coordinator.
  - The compositor offers the standard hold gesture to the surface under the pointer and forwards the touchpad's hold begin and end as the input library gives them.
  - The renderer's Wayland seat turns a hold of exactly two fingers into the same event that macOS's 'may begin' already becomes, so both platforms reach one place: the catch that holds a coasting glide. No developer-facing interface, no new event type.
  - One finger, three or four fingers, or a compositor without the protocol: nothing changes.
  - The coordinator's decision: a hold during a return past an end holds the stretch until the fingers lift, as our framework does on macOS today. A native Mac list leaves that return alone; the difference is written in the scrolling doc with what would change it, and is not built now.
- 2026-12-22T07:52Z The coordinator's decisions on the design:
  - The seat-only mapping. A hold during a return past an end holds the stretch, and the return resumes when the fingers lift or move, as a macOS may-begin does in our framework today. The difference from a native Mac list is noted in scrolling.md, not built.
  - Exactly two fingers stop a glide; one, three or four do nothing.
  - macOS's momentum end reaching the same catch is not in T449.
  - The Mac coordinator's measurement: hold-begin comes 40 to 45 ms after two fingers are down, with tap to click on or off, also right after a flick. The input library also begins a hold with one finger.
- 2026-12-22T07:55Z Compositor side committed on kit/t449-hold as 52f2522b (signed), pushed.
  - It offers the pointer-gestures protocol (version 3) and forwards the input library's hold begin (with its finger count) and end (with its cancelled flag) to the surface under the pointer only.
  - test_hold, beside test_scroll and behind the same test-input switch, makes a hold for the headless check.
  - On an arm64 build machine: build, clippy, 70 unit tests, and the scrolling and touchpad steps on both renderers passed. The new checks cover a two-finger and a one-finger hold reaching the surface, nothing with the pointer elsewhere, malformed holds refused, and test_hold refused without the test input.
- 2026-12-22T08:01Z Renderer patch written: kit/patches/rune/proposed/wayland-hold-stops-glide.patch, in the Wayland seat only.
  - A two-finger hold on one of our windows becomes a zero-movement touchpad scroll start, the same event a macOS may-begin becomes; its end becomes a cancel.
  - One finger, three or more, a hold while the fingers' scroll is still going, and a foreign surface send nothing. When the fingers begin to scroll, the hold's later end sends nothing.
  - The kit check hold.py (part hold, shard 2, our compositor only) is pushed with [skip ci]; it runs on the remote machine at the pin (to be seen failing) and with the patch.
- 2026-12-22T08:08Z Remote run 20261222-080147-66c6, the kit check hold.py:
  - At the pin it fails: the glide ran on 336 points after the hold was sent, and a return past the top went home under resting fingers.
  - With the patch: 0.0 points after the hold, the stretch held while the fingers rest and home after the lift, and a one-finger hold leaves the flick at 1650.2 of 1650. The flick part still passes.
  - One check read the glide's speed from two reads within a frame (speed 0); fixed and run again.
  - Desktop run 51004957604 on 52f2522b: green on all four parts. The compositor scope was sent to the coordinator for the outside readers.
- 2026-12-22T08:12Z Outside review of the compositor side (head 52f2522b), first reader: no security finding, no way around the test gate.
  - Accepted, to fix: holds from two touchpads can overlap (an end from the first ends the second's hold); the README's paragraph on what a client learns is corrected (delivery follows the pointer's focus, which a grab can keep; a hold tells resting fingers, which scrolling does not); the probe client's hold subscription made idempotent.
  - Also asked of the agent: a hold in progress when a grab starts or the session is paused must end or be cancelled.
  - The prompt sent had every empty pair of parentheses removed by my own cleaning step; the reader noticed and read around it. The second reader is still running.
- 2026-12-22T08:14Z Outside review, second reader, on the same head: it would not merge as it is.
  - Its main finding: nothing tracks the hold in progress, so a focus change, a destroyed surface or a grab between a begin and its end can leave one client with a begin never ended and give another an end it has no begin for.
  - The two readers disagree on whether the library already prevents this. The agent settles it from the library's source at our pin and with headless checks written first (focus change, no surface, destroyed surface, grabs, two begins, a stray end, a paused session); what fails is fixed by the compositor keeping the hold in progress itself.
  - Also accepted: no unwrap on the seat's pointer; only holds of one or two fingers are told to a client for now (the coordinator's call: three and more stay with the compositor until its own gestures are designed); a huge test time must not panic.
- 2026-12-22T08:14Z Remote run 20261222-080830-7755, the hold check with the speed read fixed:
  - At the pin: 4 of 6 checks fail (the glide ran 345.7 points after the hold, bound 114.8; the stretch went home under resting fingers).
  - With the patch, four runs in a row: all 6 pass every time. 0.0 points after the hold, glides caught at 769 to 786 of 1650 points, the stretch held at 11 to 14 points, a one-finger hold leaving the flick at 1650.0 to 1650.1.
  - The first outside reader on the compositor side found three things to fix, all accepted by the coordinator: overlapping holds from two touchpads, the README's paragraph on what a client learns, and the probe's hold asked twice. I am also checking what happens to a hold in progress at a grab and at a session pause.
- 2026-12-22T08:22Z Compositor 6910cc5c (signed, pushed): the outside readers' findings, fixed.
  - Read from Smithay's source at our pin: each client's hold object remembers the surface its begin went to. A begin replaces it (cancelling the one in progress) only within the same client. Leaving a surface cancels its hold. An end is sent only to a hold in progress. Destroyed gesture objects are removed from Smithay's list when destroyed.
  - A new headless step, holds, was written first and run on today's forwarding: 9 of 11 passed. The 2 that failed were two touchpads' holds overlapping, and three and four fingers being forwarded.
  - The fix: the compositor keeps which touchpad's hold is in progress, forwards only one or two fingers, and ends the hold cancelled at a grab's start, at the touchpad's removal and at a pause. After it, all 11 pass on both renderers, and there are 3 new unit tests.
  - A session pause cannot be made headless; unit tests cover the rule.
  - A unit test that was already there, feed::tests::a_hang_up_drops_the_end_even_with_nothing_to_write, failed 1 run in 6 on the build machine. It is not in this change.
  - The renderer patch was sent to the coordinator for the fork.
- 2026-12-22T08:23Z The renderer's side (two fingers resting become a touchpad scroll that has not moved) is on our fork as 28df50bc, tag pin-2026-12-22f, pushed by the coordinator after reading it. On the remote machine, as the agent reports: at the old pin the check fails 4 of 6; with the patch, four runs in a row pass 6 of 6 (0.0 points of glide after the hold).
  - It lands after T371, whose patch is under it on the fork, and after the outside readers' points on the compositor side are settled.
- 2026-12-22T08:28Z Pin moved on kit/t449-hold to 28df50bc (the fork's tag pin-2026-12-22f, the seat patch on top of T371's pin e), commit 3595983d (pushed with [skip ci]). The patch file moved out of proposed/, its note and table row are in the patch README, and changes.md has a Note.
  - Remote run 20261222-082438-5eb1 at the new pin: the behaviour parts hold, flick, scroll-points and window-size all pass (hold 6 of 6: 0.0 points after the hold, bound 112.7).
- 2026-12-22T08:31Z Desktop run 51009638041 on 6910cc5c: green on all four parts. The fixes, the reading of Smithay and the checks' results were sent to the coordinator. Waiting for T371 to land on main before the landing run (the coordinator's order): merge main, then a push with [x86_64].
- 2026-12-22T08:31Z blocked: Waiting for T371 to land on main; then merge main into kit/t449-hold and push for the landing run.
- 2026-12-22T08:31Z The compositor side after both readers (head 6910cc5c, desktop run 51009638041 green as reported).
  - Read from the library's source at our pin: it remembers a hold per client object, cancels on a second begin to the same client and when the pointer leaves the surface, and never sends an end with no begin. Both readers were half right: nothing is kept per device, which is why two touchpads crossed.
  - Checks written first (a new headless step, holds): focus leaving and returning, a window mapped on top, no surface under the pointer, the surface destroyed, a move and a popup grab mid-hold, two begins, a stray end, a time at the top of its range all passed on the first version. Two touchpads overlapping, and three- and four-finger holds reaching a client, failed.
  - The fix: the compositor keeps the touchpad whose hold is in progress; another's begin and end are not forwarded; the hold is cancelled before each grab, on a session pause and on the touchpad's removal; only one- and two-finger holds are told to a client; no unwrap. 11 of 11 on both renderers after it, and three unit tests.
  - A session pause cannot be made in the headless check; it is covered by unit tests of the rule only.
  - The delta is with both outside readers once more, since it is a new rule.
- 2026-12-22T08:37Z Second outside review, both readers, on 6910cc5c: no end or cancel reaches a client with no begin in any order they could construct, and a client can cause nothing.
  - To fix (both readers): the record of the hold in progress can starve other touchpads if a device never sends its end (a glitch, or a system sleep with fingers down), and the same touchpad's next begin was dropped. The rule becomes: the latest begin wins.
  - To fix (both readers): the checks for a grab cancelling a hold would pass with the cancel removed; they now read the cancel before the physical end is sent, and are proven by removing a cancel once.
  - Smaller: two more checks tightened; the cancel at a pause moved after the grab is unset; a popup grab opened from the keyboard while the pointer rests over another client's surface (a hold begun then goes to that client until the pointer moves), fixed if it is a few lines and written in the security notes if not.
- 2026-12-22T08:44Z Compositor 3c212c41 (signed, pushed): the outside readers' second round.
  - The latest begin wins: any begin ends the hold in progress (cancelled) and starts its own, so a missing end can no longer starve later holds.
  - The pause's cancel comes after the grabs end.
  - No begin is forwarded while a client's menu holds the pointer and the focus is another client's surface.
  - The grab and destroy checks now read the cancel before the touchpad's end, and a menu case was added.
  - Locally, on both renderers: unit tests 75 of 75, and the holds, scrolling and touchpad steps all pass.
  - Seen to fail: without the menu grab's cancel_hold, the popup check had a begin left open; without the menu rule, the other window got the hold.
  - The cancel of a move grab also comes from Smithay's own leave at Focus::Clear, so removing our cancel there was not tried as a proof.
- 2026-12-22T08:54Z Desktop run 51013932126 on 3c212c41: green on all four parts. The holds step (part 4) passed 13 of 13 on each renderer. Sent to the coordinator. Still waiting for T371 on main before the landing run.
- 2026-12-22T08:54Z The second round's fixes are in (3c212c41), read by the coordinator with desktop run 51013932126, green: the holds step passes 13 of 13 on both renderers.
  - The latest begin wins: a hold in progress is ended, cancelled, by any new begin, so a touchpad that never sends its end cannot keep another's holds away.
  - The grab checks now read the cancel before the touchpad's end; with the popup's cancel removed the check failed, as it should.
  - A menu opened from the keyboard while the pointer rests over another client's window: a hold begun then reaches neither client; that window gets its holds again once the menu is gone.
  - The compositor side is settled; no third outside round. It lands with the renderer's side after T371.
- 2026-12-22T08:59Z Merged main into kit/t449-hold early (T448, T450, T432 and others), commit pushed with [skip ci]. Conflicts in the check's step list, behaviour.sh and the shard list; both sides were kept. On the arm64 build machine after the merge: clippy clean, unit tests 87 of 87, and the holds, scrolling, touchpad and corner_grips steps pass on both renderers. Still waiting for T371 on main.
- 2026-12-22T09:08Z The owner, 2026-12-22, on the laptop (relayed by the Mac coordinator): 'Stop gesture still not working.' Expected: this task's change is not on the laptop yet; it lands after T371 and needs a desktop pin, since the framework's half is in it.
- 2026-12-22T12:18Z Main merged at bd766ff2 (398c8a77): the renderer's pin i (it carries f), the behaviour parts as files (hold is parts/296-hold.sh, shard 2), and T448's grip band beside holds in the headless check.
  - Every pointer grab in the merged compositor still cancels a hold first: all six set_grab sites. Main's grips.rs changes start no grab of their own (a resize still starts in state.rs).
  - Desktop run 51051853757: green on all four parts; holds 0 failed on both renderers.
  - Kit run 51051853780: arm64 all green; shard 2 ran hold, 6 of 6 PASS. x86_64 is running.
- 2026-12-22T12:33Z Kit run 51051853780 on 398c8a77 passed: every arm64 and x86_64 job green. Ready for the coordinator to land.
- 2026-12-22T12:34Z checked: The compositor offers the pointer-gestures protocol's hold to the surface under the pointer and forwards the touchpad's hold begin and end; a check under the headless compositor sees them arrive.
- 2026-12-22T12:34Z checked: The renderer's Wayland seat hears a hold and the framework stops a glide in range at once (a return past an edge is left alone, one finger does nothing, as on macOS); a behaviour check with real protocol input, seen to fail first.
- 2026-12-22T12:34Z checked: Read by both outside readers before it merges (a new thing a client can learn from the compositor).
- 2026-12-22T12:34Z On main as 3f53d06b, from kit run 51051853780 and desktop run 51051853757 on 398c8a77, both read by the coordinator.
  - Kit, arm64: the six hold lines pass under our compositor (two fingers stop a glide within 2 frames, 107.6 pt after the hold was sent against a bound of 201; the list stays where it stopped; one finger glides on to 1650.1 against 1650.0 without a hold; a hold at an edge leaves the return alone). On x86_64 the part is unjudged by design, since our compositor is built for arm64 only.
  - Desktop: four parts with 0 failed, 95 unit tests, 60 hold lines.
  - Both outside readers read it before the merge, in two rounds.
  - Left: the time from fingers down to the stop measured on the laptop, and the owner's try there. Both need the laptop's system to carry the next desktop pin, since the framework's side is in the image.
- 2026-12-27T21:40Z blocked: The owner's trial on the laptop, and the stop time measured there. The code is on main (3f53d06b).
