---
id: T2514
title: Two lines of the framework's whole run that hosted machines are said hardly ever to judge
status: done
owner: t2330-app-icon
area: kit
created: 2026-12-29
updated: 2026-12-29T06:03Z
parent: T1394
---

## Goal

Find out, for blur-keep.cheaper and for dialogs.framework and dialogs.framework_before, whether a hosted machine can judge them at all.

One that it cannot judge becomes a FIGURE line and not a check, with the reason beside it.

## Done when

- [x] For each line: what hosted runs say of it, on both processors, measured
- [x] Each is judged on hosted machines, or is a FIGURE line with its reason

## Log

- 2026-12-29T02:19Z started
- 2026-12-29T02:20Z dialogs.framework and framework_before are judged on hosted machines: in the whole run 52421226673 (arm64) the part portal-dialogs ran both steps, every line PASS. The two UNJUDGED lines come from the desktop's workflow, which by design has no program for the framework's half.
  - blur-keep.cheaper in the same run: UNJUDGED, 'no frames recorded' (not a busy machine: other cores 0.0). Being measured on both processors (gh-52432254000, gh-52432267293).
- 2026-12-29T02:41Z Why blur-keep.cheaper is not judged: not the machine. Its fifth drag and its long one press where Files covers Messages' title bar, so nothing moves and no frame is recorded (both processors, six of six; gh-52432254000, gh-52432267293, gh-52434354980). The check then said UNJUDGED, so it went unseen.
  - Repair on kit/t2514-unjudged: the fourth drag leaves the bar clear; a new line blur-keep.every-drag-moves; no frames on a quiet machine is a FAIL. Proof with two planted faults running (gh-52435052362, gh-52435072516).
- 2026-12-29T02:50Z Proven on both processors (gh-52435052362, gh-52435072516): blur-keep.cheaper judged and passing 6 of 6 (frames with the blur kept cost about half), the keep off both times is red, and the old fourth drag is red for moving nothing and for no frames. kit/t2514-unjudged 47d2331094, for the 69th; merges into joint-68 with no conflict. No workflow file changed.
- 2026-12-29T02:50Z checked: For each line: what hosted runs say of it, on both processors, measured
- 2026-12-29T02:50Z checked: Each is judged on hosted machines, or is a FIGURE line with its reason
- 2026-12-29T02:50Z x86_64 for the dialogs lines, read after I ticked the item: in the whole run 52430226518 the part portal-dialogs ran and ended 'all passed' on x86_64 too (25 s).
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:03Z done

## Result

Both lines are judged on hosted machines again. On main in 74d797e860.
