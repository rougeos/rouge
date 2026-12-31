---
id: T469
title: Scrolling: with Reduce Motion on, should a list still glide after a flick?
status: done
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-28T14:13Z
---

## Goal

Found while fixing the macOS flick (T457): with the system's Reduce Motion setting on, a list of ours stops dead when the fingers lift, on every platform. That is the renderer's design, which we kept without deciding it.

As far as the agent knows, macOS's own lists still glide with Reduce Motion on: the setting removes animations the system starts, not the movement a person's own gesture gives.

Nothing was changed. The hosted macOS runner has the setting on, which is how it was found.

## Choice

With Reduce Motion on, should a list still glide after a flick?

Today it stops dead when the fingers lift. That is the renderer's design, which we never decided. macOS's own lists appear to keep gliding with the setting on.

1. Glide as usual: the glide is the person's own gesture, not an animation we start (my lean)
2. Keep today's: stop at the lift when Reduce Motion is on
3. Glide, but shorter

Lean: 1

## Answer

- 2026-12-22T13:54Z option 1: Glide as usual: the glide is the person's own gesture, not an animation we start (my lean)

## Done when

- [x] The owner has said whether a list glides after a flick when Reduce Motion is on.
- [ ] The behavior matches the answer on Linux and macOS, with a check; kit/docs/scrolling.md says it.

## Log

- 2026-12-22T11:17Z asked: With Reduce Motion on, should a list still glide after a flick? Today it stops dead when the fingers lift. That is the renderer's design, which we never decided. macOS's own lists appear to keep gliding with the setting on. (1: Glide as usual: the glide is the person's own gesture, not an animation we start (my lean); 2: Keep today's: stop at the lift when Reduce Motion is on; 3: Glide, but shorter)
- 2026-12-22T13:54Z answered: option 1 (Glide as usual: the glide is the person's own gesture, not an animation we start (my lean))
- 2026-12-22T13:54Z checked: The owner has said whether a list glides after a flick when Reduce Motion is on.
- 2026-12-22T13:54Z The owner answered, 2026-12-22T13:54Z: option 1, "Glide as usual: the glide is the person's own gesture, not an animation we start".
  - So a list glides after a flick with Reduce Motion on, on Linux and macOS. What Reduce Motion still removes is unchanged: the animations we start ourselves (a scroll to a position asked by code, a spring back that is not the person's own, entrance and exit motion).
  - Given to the scroll agent (who found it in T457), after its current run is read: find whether the stop is in the renderer or in our backend, change it there (a renderer change as a proposed patch for the coordinator to push), with a check on both platforms and the line in kit/docs/scrolling.md.
- 2026-12-22T13:54Z started
- 2026-12-22T14:01Z The scroll agent: the stop under Reduce Motion is in the renderer (rune-runtime's scroll code), not in kit.
  - Under Reduce Motion a trackpad pan went as plain wheel deltas (no stretch past an end), its lift snapped at rest, and the touch and trackpad coast step was instant.
  - Proposed patch: kit/patches/rune/proposed/glide-under-reduced-motion.patch on kit/t469-reduce-motion-glide (af795df7), against the fork's f3f5be97. A physics switch, off in every preset, makes the gesture's own sites read Reduce Motion as off. Sent to the coordinator to push to the fork.
  - Unchanged, still jumping: a scroll asked by code (and key paging), a scroll into view, a wheel click's smooth step, a fling asked by code, stick to bottom.
  - For the coordinator to decide: snap points after a flick (still jump), touch screens (share the same path, so they would glide too), a glide toward an end that shrank.
- 2026-12-22T14:02Z The scroll agent found the stop in the renderer and wrote the change as a proposed patch (five files, 43 changed lines): a switch on the scroll physics, off in every preset, read at the gesture's own sites (the touchpad pan's routing, the lift, the coast and its edge return, the two-way pan). Left jumping under Reduce Motion: a scroll asked by code and key paging, a scroll into view, a wheel click's smooth step, a fling asked by code, stick to bottom.
  - The coordinator's calls on three cases the agent did not decide: a flick on a list with snap points glides to its snap point (the settle is where the person's own flick ends); a touch screen's fling and pull follow the same switch; a glide toward an end that shrank under it stays as it is. These are the coordinator's reading of the owner's answer, which named the flick.
  - The patch goes to the fork after one proof on the remote machine with the switch set.
- 2026-12-22T14:21Z Proof on the remote machine (run 20261222-140830-6d68), kit at the fork's pin-2026-12-22k with and without the proposed patch and the switch, reduced motion forced through inspect.
  - Without: flick.flick-short.reduced-motion, flick.flick.reduced-motion and flick.medium.reduced-motion FAIL (travel 370, 405 and 244 points against 4,570, 3,178 and 843 with it off).
  - With: all three PASS, within 0.1% of the travel with it off.
  - A scroll asked by code still jumps under reduced motion (flick.code-scroll.jumps) and glides without it (flick.code-scroll.glides), on both builds.
  - With reduced motion off, nothing else changed: behaviour flick, hold, scroll-points and canvas-pan, and conformance mac-list, pan-both, scroll-replay and scroll-bar (104 PASS), give the same verdict on every line.
  - The patch now covers a settle onto a snap point where a gesture ends, as the coordinator decided.
- 2026-12-22T14:23Z The proposed patch, read whole by the coordinator, is on the renderer fork: 0642cfaf, tag pin-2026-12-22l, on top of k.
  - The agent's proof before the push (remote run 20261222-140830-6d68, kit at pin k with and without the patch, reduced motion forced through inspect): the three new flick checks FAIL on the base build (a flick stops dead, travel 243 to 405 against 843 to 4570 with motion on) and PASS patched (travel equal to motion on, within 0.03); a scroll asked by code still jumps on both; behaviour flick, hold, scroll-points and canvas-pan 40 PASS patched against 37 plus those 3 FAILs; conformance mac-list, pan-both, scroll-replay and scroll-bar 104 PASS on both, every line the same verdict.
  - Snap points: a gesture's settle onto a snap point runs too; no check exists for it yet, asked for.
  - macOS: no check judged the no-glide path before (UNJUDGED at once under Reduce Motion), so no bound moves; the check now judges twice. Not run yet: it needs a macOS build at the new pin.
  - Next: the branch's pin to l, its run on both architectures and macOS, read by the coordinator.
- 2026-12-22T14:33Z Pin moved to the fork's 0642cfaf (pin-2026-12-22l) on kit/t469-reduce-motion-glide (9913a638), with the patch's record, scrolling.md and changes.md.
  - New headless check for snap points (tests/lib/scroll_reduced.py, conformance mac-list). At pin k without the switch scroll.reduced.snap-flick-glides FAILs (no frame moves after the lift); at pin l with it, it PASSes (62 frames, the same snap point as with reduced motion off). scroll.reduced.code-snap-jumps passes on both. Remote run 20261222-142742-f122.
  - Kit run 51083577605 started by hand, with x86_64 and macOS.
- 2026-12-22T15:22Z Main merged into the branch, as the coordinator asked (changes.md, both entries kept), as f789b74a on a scratch branch. Not pushed to the branch while run 51083577605 is queued.
  - Remote run 20261222-151426-de5d on f789b74a: build and type check pass.
  - Conformance scroll groups 109 PASS. Behaviour flick, hold, scroll-points, canvas-pan, range and autocorrect 67 PASS. Nothing failed.
- 2026-12-22T16:25Z Run 51083577605 on 9913a638 read by the coordinator: every job green on arm64, x86_64 and macOS; no FAIL and nothing unjudged in the arm64 and macOS jobs. The lines of the change: scroll.mac-flick.glides and scroll.mac-flick.glides-reduced-motion on macOS (glide 1136.6 against 1136.9 wanted), flick.*.reduced-motion on Linux (travel equal to the travel with the setting off, within 0.03), scroll.reduced.snap-flick-glides, and scroll.reduced.code-snap-jumps (a scroll asked by code still jumps). Landed on main as 61ff9802: the list of changes resolved keeping both entries; the pin files equal the branch's. Main's renderer pin is now the fork's pin-2026-12-22l, which also holds the held-input hook: that hook is unset by default, so it does nothing until T444's own change lands.
- 2026-12-22T16:27Z Run 51083577605, compared with main's last green kit run (51068646038): no check changed verdict or was removed. The only new lines are this task's 8.
  - The hold checks moved only within timing.
  - No check in kit's runs covers a debug build.
  - The coordinator landed it as 61ff9802.
- 2026-12-22T16:28Z The scroll agent compared every arm64 and macOS verdict of run 51083577605 with main's last green kit run (51068646038), since the new pin also brings the held-input hook and a debug-build fix: nothing changed verdict and nothing disappeared; the only new lines are this task's eight; the lines about two fingers stopping a glide are the same within timing (stops-at-once 184.1 against 183.1).
- 2026-12-22T16:58Z done
- 2026-12-28T14:13Z Kit coordinator: scroll.mac-flick.glides-reduced-motion FAILED on macOS 27 in run 52306904173 (the 60th's branch), where it was unjudged before.
  - The glide was 1226 points against 403 wanted, from a measured speed of 2022 points a second. On macOS 15 the same run passed.
  - The runs of main skip macOS 27, so it holds back no landing. To look at with T1497, first whether the speed that the window measured is the one of the last posted movement.

## Result

On main as 61ff9802: a flick glides, stretches and returns with Reduce Motion on; the renderer pin is pin-2026-12-22l. Main's run 51111452443 (61d1c92b) is green on arm64, x86_64 and macOS, read by the coordinator: behaviour 332, 359, 584 and 457 PASS, pictures 672, conformance 252, nothing failed, nothing unjudged.
scroll.reduced.snap-flick-glides and scroll.reduced.code-snap-jumps pass there.
