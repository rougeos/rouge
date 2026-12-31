---
id: T2801
title: Accessibility — Report where content moved when a scroll area has role none
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T06:06Z
parent: T2792
---

## Goal

A person can drag the contents of a scroll area with role none. The accessibility tree still puts the content at its starting position. That can send a tool that uses those coordinates to the wrong row.

In T2792, run 52801140259 on arm64, the scroll area was 300 pt high. A 100 pt upward drag moved the top of the 900 pt document to −100 pt. With short content the drag stretched it to −46.48 pt. The accessibility tree reported 0 pt for both, with touch and with a trackpad. Omitting the role gave the correct positions.

Use the backend sample at b649bc64cb. Compare the offset inherited by the child when the scroll node is present with the one inherited when it is left out. T2792 covers the movement under both inputs.

## Done when

- [ ] On both architectures, compare the displayed position of a child and the position reported to accessibility during a scroll, during stretch and after release. Include a plain scroll area and one with role none.
- [ ] Keep the presentational scroll area out of the accessibility tree while reporting the location of its children correctly. Check nested scroll areas so each offset applies once.

## Log

- 2026-12-30T17:30Z I checked the empty List and Table in arm64 run 52802049103. They moved 60.11 and 59.30 pt, then returned to rest. With role none the tree reported no movement. Without that role it reported 60.1 and 59.3 pt. Turning off stretch kept the List still in both readings.
- 2026-12-30T18:54Z assigned: kit-coordinator
- 2026-12-30T21:49Z started
- 2026-12-30T21:49Z Read the pinned renderer (831390f). Cause: rune-runtime-a11y/src/a11y/tree/scroll.rs, enter_with_exiting (about line 546) adds a scroll area's offset to its children even when the area is not a node; node.rs (about line 671) takes it back only through that node's transform. With role none there is none, so children stay at the start. Writing the check in Kit's backend; a fix looks to belong in the renderer.
- 2026-12-30T21:49Z Check pushed (4ecad94a72): told position against drawn position on every frame, touch and trackpad, long and short areas, and nested areas. Run on hosted arm64 gh-52847002827 and x86_64 gh-52847023093 against the pinned renderer; expected to fail.
- 2026-12-30T21:57Z Red on arm64 gh-52847002827 (pinned renderer): 282 told places wrong in the one-area check and 1486 in the nested one, all with a role-none area; no plain case wrong. Next: a trial of a three-file renderer change, on both processors, built with a patched copy of the pin.
- 2026-12-30T22:51Z The repair is in the renderer, so the pin is for the coordinator. Proposed patch on kit/t2801-scroll-none: kit/patches/rune/proposed/scroll-left-out.patch (three files).
  - Red against the pin, green with the patch: arm64 gh-52854246042, x86_64 gh-52854270348.
  - Those runs also read the updates sent to a screen reader: with role none they stayed at the starting place on the pin, and followed with the patch.
  - The two checks on the branch stay red until the pin has the patch, so they land with it.
- 2026-12-30T22:51Z blocked: Waiting for the framework's coordinator to put the proposed renderer patch in the pin; the branch's checks are red until then.
- 2026-12-30T22:51Z Read by the coordinator at 99ade3c6da, with the proposed change to the renderer: right. It goes into the 83rd build, together with the renderer's changes for long menus (T1543), as one new version of our fork.
  - Without the change a scroll area with role none tells a screen reader the content's starting place, on both processors; with it the told and the drawn place agree in every frame.
  - Not tried with a real screen reader, nor on macOS.
- 2026-12-30T22:51Z unblocked
- 2026-12-31T01:13Z started
- 2026-12-31T01:25Z Merged into kit/t1543-join with the renderer's commit df36ae95 in the pin; results to follow from the hosted runs.
- 2026-12-31T03:05Z The work goes on under T1543, with which it joins the 84th build; its own part is finished on kit/t1543-join
- 2026-12-31T03:59Z In kit/t1543-join at d2b25dc4ac. Its view.rs check passes with the pinned renderer (gh-52892477862) and fails with the renderer's patch taken out (gh-52893523851).
- 2026-12-31T04:26Z Joined in kit/joint-84 (the 84th build) with the long menus
- 2026-12-31T06:06Z assigned: kit-coordinator
- 2026-12-31T06:06Z In the 84th build, whose last runs are going; it closes when that build is on main. Nobody is at work on it now.
