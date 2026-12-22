---
id: T457
title: macOS: a flick stops one frame after the fingers lift
status: done
owner: scroll agent
area: kit
created: 2026-12-22
updated: 2026-12-22T12:00Z
---

## Goal

The owner, 2026-12-22:

"The scrolling was improved on Linux, and is now terrible on mac."

What the owner's own recording shows (the canvas on the Mac, eleven seconds of scrolling just before the remark): while the fingers are down the list follows them one for one. After each lift, the list glides for one frame, 15 to 19 ms, and stops. In 13 flicks of 1,700 to 10,700 points a second, the list went 30 to 185 points after the lift where macOS's own momentum went 350 to 2,200 in the same 300 ms.

The stop comes when macOS's first momentum event arrives. We run our own glide after the lift and ignore the system's momentum, by design; something now lets that event end our glide.

Find which change did it (the renderer's move to upstream's head, T042, and the scroll distance change, T369, are both in the build the owner runs), fix it where the fault is, and find why the macOS checks did not see it.

## Done when

- [x] The cause is named: the commit, and what in it ends the glide.
- [x] A check on macOS that fails before the fix: a lift followed by the system's momentum events, as a trackpad sends them, glides as far as the model says.
- [x] Fixed; the owner's recording replayed through the fixed build glides after every lift.
- [x] Checked by the coordinator, on main, and the owner's canvas and Tasks app rebuilt from it.

## Log

- 2026-12-22T09:03Z started
- 2026-12-22T09:09Z Cause found, and the coordinator's reading refuted: the system's momentum does not end our glide on macOS, the glide never starts.
  - In the owner's recording, after each in-bounds lift the list moves exactly the finger deltas not yet drawn (31 to 185 pt), then nothing.
  - Commit 083ccff0, the port to upstream's head. Upstream added a host trackpad momentum, forced on for macOS by the host, at start and on every wheel event. It turns off the renderer's own glide and expects the system's momentum events to move the view, while our backend drops those events by design.
  - The T369 renderer change is ruled out: it is Wayland only.
  - Next: a renderer patch so the host momentum is on only when the app has not chosen its own glide, and a macOS check that fails first.
- 2026-12-22T09:10Z The cause, from the scroll agent (2026-12-22T09:09Z), which refutes the coordinator's first reading: the glide never starts.
  - The one frame of movement after a lift is the finger's last deltas that had not been drawn yet, to the point (31, 30, 41, 73, 100, 185, 177, 148, 53, 62).
  - The commit is 083ccff0, the renderer's move to upstream's head (T042). Upstream added a mode in which, on macOS, the view is moved by the system's own momentum events and the renderer makes no glide; the host forces that mode on for macOS. Our backend drops the system's momentum by design. With both, nothing moves after the lift.
  - Our earlier patch for the same question (off in our presets) was not carried at the port, because upstream had its own.
  - The scroll distance change (T369) is ruled out: it touches Wayland files only. A recording from the day before, at the older pin, shows the same system events and our glide going 900 to 4,200 points.
  - Why the port's gate did not see it: no macOS check lifted the fingers.
  - The fix: a renderer patch; the host's mode applies only when the app has not chosen its own glide. It goes on the fork after the fonts and hold patches, and lands on main after T371.
- 2026-12-22T09:36Z On the macOS VM, scroll.mac-flick.glides (a flick posted through the system with its momentum after the lift) fails at pin-2026-12-22f: glide 0, the list stops at the fingers' 240 pt.
  - With the patch (kit/patches/rune/proposed/own-glide.patch, ScrollPhysics::own_glide), the last 30 of 30 runs glide 946 to 2,298 pt past the fingers. The model gives 1,347.
  - Three of the first seven patched runs did not glide, for a reason not yet found. An unpatched rebuild is under way to look at the frames.
  - The patch has been sent to the coordinator to push as the fork's next pin.
- 2026-12-22T09:37Z The fix is written and on our fork (17e0db91, tag pin-2026-12-22h; read by the coordinator before the push): 23 lines in three files. A scroll physics can say it keeps its own glide, and the renderer's one reader of the host's choice then answers no; kit sets it for both of its physics. Off by default, so the renderer's other users see no change.
  - The check that fails first, on the macOS test VM (the scroll agent): a flick posted with the system's own phases, then the system's momentum 5 ms after the lift. Unpatched: the list stops at exactly the fingers' 240 points. Patched: 30 of the last 30 runs glide, 946 to 2,298 points past the fingers.
  - Not explained yet: three of the first seven patched runs did not glide. It does not land until those are understood.
  - Corrected by the agent: our earlier patch was dropped at the port as unused, not because upstream had the same idea. The real gap was that the macOS behavior was held only by a comparison made by hand, which was not made against upstream's new mode.
- 2026-12-22T10:06Z The three patched runs that did not glide: another session's pointer checks on the shared macOS VM, not the fix.
  - Another agent's grip probe posted hover and drag input on the VM from 01:13 to 01:30:55 (VM time). My failing runs fall between 01:26 and 01:30.
  - Since it ended, 100 and more patched runs have glided, the first patched window included (12 of 12, with the first check's timing).
  - The check now waits for its condition instead of passing or failing by luck. A probe stroke must arrive and be drawn first.
  - An attempt is unjudged and made again, up to three times, when: another window is over ours; another program moves the pointer or presses a button during it; the fingers' movement does not all arrive; or the window stops drawing. One foreign pointer move was caught that way.
  - The glide is judged against the physics for the speed the window measured, from the events it took with their own times: v0 T / 4 within 5%. The predictions matched within 4 pt.
  - Unpatched at pin-2026-12-22f: FAIL 3 of 3, glide 0, with the window drawing throughout.
- 2026-12-22T10:06Z Other places where the ported host makes a macOS scrolling choice over the app's (point 5):
  - The stretch at an end: with the host momentum, the host's own curve (a 10 pt dead zone, then a twentieth of the pull) replaced our physics' stretch. Fixed by the same patch, since it goes through the same reader.
  - The two-way free pan only runs on the renderer's own trackpad path, so with the host momentum two-way views did not pan freely on macOS either. Fixed by the same patch.
  - The wheel path's use of the host trackpad: the same reader, fixed.
  - Not a choice over ours: shift does not turn the wheel sideways on macOS, because the system does it. Frame pacing for precise scrolls is timing only.
  - The scroll bar's fade: nothing macOS-specific in the renderer's scroll bar.
- 2026-12-22T10:19Z The check after the fix of its waits: 50 PASS in a row in the macOS test VM, no attempt unjudged.
  - The glide matched our physics for the launch each run measured within 0.4 pt; launches ranged 3,382 to 6,067 pt/s, because the system merges and re-times posted events.
  - It now judges within 5% of that, and that every momentum event was dropped. Unpatched: FAIL 3 of 3, glide 0.
- 2026-12-22T10:19Z The owner's strokes, three ways:
  - The 16 lifts of the failing recording, replayed through a real window in the VM: 0 pt after every lift at the port's pin without the patch; 250 to 1,650 pt past the fingers with it (the system's momentum for those lifts summed 350 to 2,600).
  - Against the older pin: in the owner's recording at that pin, 11 fast lifts went on, until the next touch, within 10% of what our physics gives for the movements the window took; the fixed window matches that physics within a point. Lifts where the list's end came first went on less.
  - A replay re-times events, so some replayed lifts went further than the recording's (up to 5,900 pt for a 14,000 pt/s flick).
- 2026-12-22T10:19Z Upstream's f7b14de30 (2026-12-15) brought in host trackpad momentum, with the per-wheel write. Written in the patch note and as a paragraph in the upstream reading's directions to watch.
  - Main merged (T371), the pin at h. Run 51032323639 started by hand with every job, since a docs-only head starts none.
- 2026-12-22T10:36Z The hosted macOS runner, first try (run 51032323639): the check said PASS vacuously. The list took the fingers' 240 pt and 28 momentum events, all dropped, and glided 0; but the launch the window measured was 0, so the want was 0 too.
  - Fixed in d7591a70: a launch under 2,000 pt/s (the flick is about 5,000) is unjudged with the gaps between the movements as the window took them; a pass needs a want above 0.
  - UNJUDGED is its own exit status. The macOS job stays green with a warning on the run and the line in its summary, and the fork's gate step 5 runs the check in the macOS test VM.
  - The VM is lent to the T444 agent meanwhile.
- 2026-12-22T10:58Z Why the check fails on GitHub's hosted macOS runner (run 51038174050, the window's own record kept in the run's logs): the runner's session has Reduce Motion on.
  - Under Reduce Motion the renderer stops a trackpad scroll dead at the lift, by design, so no glide is right there; the system's momentum arrived and was dropped as it should.
  - The runner also merges the posted movements (all 240 pt in one event in one attempt) and draws on the CPU, with no GPU.
  - Now (e657fd5a): the job tries to turn Reduce Motion off first, and the check says UNJUDGED at once when it is still on. The fork's gate step 5 runs it in the macOS test VM, where it is off.
- 2026-12-22T11:16Z The check runs on GitHub's hosted macOS runner, judged, both ways:
  - Run 51040061776 (e657fd5a, the job turning Reduce Motion off first): PASS, glide 1,535.4 pt against a want of 1,535.4 for the launch the window measured (5,517 pt/s); 31 momentum events, all dropped.
  - Run 51041944181 (c302eb45, a temporary commit with kit's own glide off): FAIL, glide 0, the list stopped at the fingers' 240 pt.
  - The temporary commit is reverted in 564cb5ed.
- 2026-12-22T11:17Z The agent's answers to the three conditions, 11:16Z (its report; the landing run is still to be read by the coordinator):
  - The three early runs that did not glide fell inside another session's pointer checks on the shared test VM; since then 100 and more patched runs glided, and the check now waits for its condition and retries when another program moves the pointer. 50 passes in a row, worst error 0.4 pt.
  - The hosted macOS runner can judge it: PASS with the fix (glide 1,535.4 against a want of 1,535.4), FAIL with kit's own glide turned off (glide 0). One vacuous pass was found on the way and closed.
  - The owner's 13 lifts replayed through a real window: 250 to 1,650 pt past the fingers with the fix, 0 for every lift at the port's pin without it.
  - Found on the way: with Reduce Motion on, a list stops dead at the lift (T469, the owner's question).
- 2026-12-22T11:22Z Main merged at 3842c447 (the renderer's pin i, which carries h). The macOS job turns Reduce Motion off on a hosted runner only (7b5d58c5); the check itself only reads it.
  - Landing run 51044365550 on 64c1db2c, with x86_64 and the macOS job.
- 2026-12-22T11:55Z Landing run 51044365550 on 64c1db2c passed: every arm64, x86_64 and macOS job green. PASS scroll.mac-flick.glides on the hosted runner: glide 1,820.2 pt against a want of 1,820.2. Ready for the coordinator to land.
- 2026-12-22T11:56Z checked: The cause is named: the commit, and what in it ends the glide.
- 2026-12-22T11:56Z checked: A check on macOS that fails before the fix: a lift followed by the system's momentum events, as a trackpad sends them, glides as far as the model says.
- 2026-12-22T11:56Z checked: Fixed; the owner's recording replayed through the fixed build glides after every lift.
- 2026-12-22T11:56Z On main as bd766ff2, from run 51044365550 on 64c1db2c read by the coordinator: 19 jobs green on both architectures; on the macOS job the flick check passes (glide 1820.2 against a want of 1820.2, 25 of 25 momentum events dropped).
  - The cause: upstream's commit that brought in host trackpad momentum made the macOS host leave the glide to the system's momentum, which we drop by design. The fix is the fork's own-glide setting, which kit turns on for every platform.
  - Next: the owner's canvas and Tasks app rebuilt from main.
- 2026-12-22T12:00Z checked: Checked by the coordinator, on main, and the owner's canvas and Tasks app rebuilt from it.
- 2026-12-22T12:00Z done

## Result

On macOS a flick glides again after the lift, on main as bd766ff2; the owner's canvas and Tasks app are rebuilt from it and running.

The owner, 2026-12-22: "The scrolling was improved on Linux, and is now terrible on mac."

The cause: the renderer's newer base made its macOS host leave the glide after a lift to the system's momentum, which we drop by design, so a list stopped where the fingers left it. The physics now keeps its own glide on every platform (a setting on our fork, turned on by kit).

Read by the coordinator in the landing run: 19 jobs green on both architectures, and on the macOS job a flick posted through the system glides 1820.2 pt against a want of 1820.2, with every one of the system's momentum events dropped. By the agent's runs, the same check fails without the fix (glide 0), and the owner's 13 recorded lifts replayed through a real window glide 250 to 1,650 pt with it and 0 without.

The fork's gate now names this check, so a later move of the renderer cannot lose the glide unseen.

Not verified: nobody has flicked a real trackpad on the new build yet; that is the owner's to feel. With Reduce Motion on, a list still stops at the lift (T469, the owner's question).
