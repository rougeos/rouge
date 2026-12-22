---
id: T390
title: Shell surfaces: a reserving piece declares its thickness, and its space is reserved at its first commit
status: done
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T06:28Z
---

## Goal

A shell surface that reserves space (the strip today, the bar and the dock later) says how thick it is, and the framework reserves that space at its first commit, before anything is drawn.

Why: on the play image's run of 2026-12-22 the session reached its 2-second bound before the strip had reserved its space. The first windows were placed on the whole screen and moved when the space arrived: a person would see windows jump at sign-in.

The cause, from the compositor agent's reading: the strip's height is fitted to its content, so the framework knows it only after the first layout, and the reservation travels with the first painted frame. On the VM that frame takes about a second of processor time (about seven times the build machine), with four processes starting at once on a cold disk.

The coordinator's design (an interface change in the framework, not the owner's decision):
- a shell surface that reserves space declares its size across its edge, as a prop;
- the framework sends the reservation on the surface's first commit;
- content taller than the declared size is clipped and said in the log;
- the rule that a window placed before the space arrived is placed again stays, as the fallback for a piece that is late anyway;
- the session's 2-second bound is not raised.

## Done when

- [x] A reserving shell surface declares its thickness; the reservation is in the compositor at the surface's first commit, seen in a check that reads when the usable area shrank against when the first frame was presented.
- [x] The strip uses it; its docs (kit/docs/shell-surfaces.md) and an entry in kit/docs/changes.md say so.
- [x] On the image: the time from the session's start to the strip's reservation is printed by the graphics check, and READY no longer goes out at the bound for want of the strip.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T03:28Z started
- 2026-12-22T03:38Z Checked first: our layer map counts a surface's exclusive zone at its first commit, with no buffer. Smithay's arrange reads the committed zone of every mapped layer, and we map a layer surface when it is created. The renderer's layer surface sends its placement, zone included, before its first commit. So no compositor or renderer change is needed.
  - Commit 4ff5c618 holds the checks alone, pushed to see them fail:
  - session-start: the strip's first commit holds its zone, and the usable area shrank before its first frame;
  - shell (sway): the reservation follows a declared thickness, taller content is clipped and said once, and a reserving bar with no thickness is not shown;
  - kit-core unit tests (written, and failing to compile against the old core, locally).
- 2026-12-22T04:01Z Run 50964954099 on the checks alone (4ff5c618) failed where it should:
  - session-start: the strip's first commit holds zone Neutral, and the usable area never shrank;
  - shell: taller content moved the window to 70 with no line, and a bar with no thickness was shown.
  - Something else surfaced in that run: the strip never reserved its space at all within the check's 10 s, and READY went out at the 2 s bound. On main's latest run (e8bebc54) it reserves 29 points. The one difference for the strip in that commit is KIT_SHELL_TRACE=1, which the check now sets in the pieces' launcher. Being read; the next run prints the strip's own lines.
  - Pushed the fix as 6f3fe139.
- 2026-12-22T04:20Z Run 50968296925 on the fix (6f3fe139): everything passes but one check.
  - The unit tests pass, and so do the macOS compile and conformance.
  - sway: the bar follows its thickness; content of 60 in a thickness of 44 is clipped, said once, and the window stays at 44; a bar with no thickness is not shown, and says why.
  - Our compositor: the strip's first commit, with no buffer, holds Exclusive(33). READY=1 at 119 ms (pixman) and 204 ms (gles), against 1453 and 292 on main. The first window ends at 767, above the strip.
  - The one failure: zone-before-first-frame read the log about 100 ms after the strip's first commit, before any frame. d9a02b7a makes it wait for the frame, bounded at 10 s.
- 2026-12-22T04:20Z checked: A reserving shell surface declares its thickness; the reservation is in the compositor at the surface's first commit, seen in a check that reads when the usable area shrank against when the first frame was presented.
- 2026-12-22T04:21Z Correction: I ticked the first 'Done when' item one step early. Its frame half (the usable area shrank before the first frame was presented) is not yet seen passing; that is d9a02b7a's run. The tool has no way to untick, so this line stands for it until that run is read.
- 2026-12-22T04:37Z From the image's gate (run 50965668633): on the image the strip reserved its space 4.2 s after the compositor started, READY went at its 2 s bound, and the first window was then placed again from 172,40 to 8,36: it jumps to the top left instead of keeping its place. With this task's fix the session's start no longer meets that. The fallback itself is still wrong and is owed after: a window that still fits does not move, one that does not moves the least.
- 2026-12-22T04:40Z Run 50971129504 on d9a02b7a: green, every job (build, macOS, compositor, conformance, unit-pictures, shards 1 to 3).
  - session-start: READY=1 at 110 ms (pixman) and 181 ms (gles); the strip's first commit carries Exclusive(33), with no buffer; the usable area shrank 2020.8 ms (pixman) and 212.3 ms (gles) before the strip's first frame was presented.
  - The trace variable: not settled by these runs. My reading is sent to the coordinator; one run on main's code, with and without the variable, would settle it.
- 2026-12-22T04:41Z Landed on main, read by the coordinator on run 50971129504 (every job green, head d9a02b7a): a reserving surface declares its thickness, and its space reaches the compositor with its first commit. In the check the session is ready at 110 ms on the software renderer and 181 ms on the GPU one, against 1453 and 292 ms before.
  - The trace variable: closed. On the image's run the strip had it set and still reserved its space; it was only slow, because main's design waited for its first frame. No further run for it.
  - Still owed after this task: the fallback that places a window again moves it to the top left instead of the least (seen on the image).
- 2026-12-22T04:42Z checked: The strip uses it; its docs (kit/docs/shell-surfaces.md) and an entry in kit/docs/changes.md say so.
- 2026-12-22T06:22Z assigned: coordinator
- 2026-12-22T06:22Z On main since d9a02b7a's landing; the compositor's agent has no more work on it. What is left is the reading on the image: the second pin's image run (50980325407, on base/kit-pins) is the first to hold this change, and the image's agent reads the strip's reservation time in its graphics check when it ends. The coordinator closes the task on that reading.
- 2026-12-22T06:28Z checked: On the image: the time from the session's start to the strip's reservation is printed by the graphics check, and READY no longer goes out at the bound for want of the strip.
- 2026-12-22T06:28Z checked: Checked by the coordinator and on main.
- 2026-12-22T06:28Z done

## Result

On main since the landing of d9a02b7a, and now seen on the image (run 50980325407, read by the coordinator).

A reserving piece of the shell declares its thickness, and its space is reserved at its first commit, before it has drawn anything. On the image the strip's 33 points were reserved 1,130 ms after the compositor started, and the session said it was ready at 1,086 ms, when every piece was in; before, it waited for the 2-second bound and logged a warning.

No window is moved after it opens any more: Tasks and the demo were each placed once.
