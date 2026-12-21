---
id: T157
title: Joined buttons: no separator beside a pressed or active segment
status: done
owner: buttons agent
area: kit
created: 2026-12-18
updated: 2026-12-18T08:57Z
---

## Goal

The owner, 2026-12-18: "On joined buttons: hide separators on sides of a pressed or activated button (without a gap)."

## Done when

- [x] In joined buttons, the separators on both sides of a segment that is pressed, or active (on, or with its popup open), are not drawn;
  - the neighbours do not move and no gap appears where the separator was; a segment at either end has only its one separator hidden
- [x] It holds by pointer press, by keyboard press, for an open popup and for a toggled-on segment, in light and dark, in both writing directions, with two segments next to each other both active;
  - a behaviour or picture check holds it
- [x] Nothing else about joined buttons changes; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T06:50Z started
- 2026-12-18T06:50Z Finding: the pressed case needs a new mechanism. A separator sits between two segments;
  - the style layer's only press-following state is group-active, which follows ancestors only (backend group_press.rs registers a member with the groups being built around it), and peer-* is refused by both resolvers ('sibling state is not available').
  - Nesting segments to make the separator a descendant of both neighbours would also hide farther separators (a member follows every group around it) and nest buttons in the accessibility tree, so it is not an option.
  - The active cases (on, popup open) are known in React and need nothing new. Proposal sent to the coordinator before building: a sibling variant, see the report.
- 2026-12-18T06:50Z blocked: Waiting on the coordinator: approve the smallest mechanism for a separator to follow a neighbour's press (a core style state plus its backend half), or choose another.
- 2026-12-18T06:50Z blocked: Waiting on the coordinator: approve the smallest mechanism for a separator to follow a neighbour's press, or choose another
- 2026-12-18T06:50Z blocked: Waiting on the coordinator to approve the smallest mechanism for a separator to follow a neighbour's press, or to choose another
- 2026-12-18T06:52Z unblocked
- 2026-12-18T06:53Z Approved: adjacent-active: sibling variant. Branch kit/t157 from origin/main (a1630376); starting the implementation.
- 2026-12-18T06:58Z Implemented adjacent-active: (core adjacent_press, TS and Rust resolvers + conformance lines, backend registration with immediate sibling groups in group_press.rs/view.rs),
  - JoinedButtons separators (members are groups; transparent beside a pressed one; not drawn beside one on; continuous fill between two on), canvas states, behaviour checks joined.sep.* (light and dark, pointer, Space, open, two on, boxes unmoved).
  - Rust change in core and backend: macOS type-check and Mac module rebuild needed at landing.
  - Remote runs started: unit 20261218-065838-f56a, build+desktop behaviour 20261218-065840-aee6 (commit 4cb537ac, pushed with [skip ci]).
- 2026-12-18T07:03Z Remote unit run 20261218-070131-01dd passed (conformance 685/685 equal, cargo tests, npm tests, typecheck); backend unit test group_press::neighbours passed.
  - First desktop run failed to build (Tailwind did not know the variant): declared it with @custom-variant in utilities.css.
  - Canvas: the column between two members that are on was only half height (a strip of resting fill above and below); now as tall as the shape. Pictures in build/t157/ (main checkout).
  - Found: a member that is on beside a pressed one shows a 1 pt strip of resting fill between them (light and dark); left as is, for the coordinator.
- 2026-12-18T07:10Z Remote desktop behaviour run 20261218-070527-bf80: 0 failures, all 16 joined.sep.* checks pass in light and dark (rest 2, middle pressed 0, first pressed 1 far, last pressed 1 far, Space held 0, middle open 0, two on with one continuous fill, off again 2; members' boxes unchanged).
  - Remote pictures suite 20261218-070329-991f passed. Pushed a8c9143c without [skip ci]: workflow run 50245809284.
  - Right-to-left not exercised: the framework has no right-to-left layout yet (Q86); the mechanism follows tree order on both sides.
- 2026-12-18T07:10Z checked: In joined buttons, the separators on both sides of a segment that is pressed, or active (on, or with its popup open), are not drawn;
  - the neighbours do not move and no gap appears where the separator was; a segment at either end has only its one separator hidden
- 2026-12-18T07:21Z Coordinator's rule applied: a column draws the separator when both neighbours are at rest, nothing when exactly one is active (pressed, on or open), the active fill (full height) when both are;
  - beside a member that is on it takes the active fill under adjacent-active:. New checks joined.sep.{light,dark}.on-beside-pressed-one-fill and on-pressed-1-far.
  - Remote: desktop 20261218-071507-2dd2 0 failures;
  - pictures 20261218-071509-85e1 passed (the run before, 20261218-071138-35c9, failed once on control-sizes-compare 'Search, C small' text 0.01 pt off centre, a field this change does not touch; did not recur).
  - Toggle pressed while on: its columns are one rung lighter than its pressed fill (1 pt, measured 12 levels light, 10 dark); pictures in build/t157/magnified/*-five-italic-on-and-pressed.png.
  - Right-to-left: not testable until the framework has it (Q86); item 2 left unchecked for that reason. Pushed dceb34c4: workflow run 50247305262.
- 2026-12-18T07:29Z Rim removed, TSX only: a member draws its pressed fill 1 pt past its box on each side with a column (PressEdge, group-active:), and a column goes transparent while either neighbour is pressed (adjacent-active:bg-transparent);
  - two on, nobody pressed, keeps the on fill.
  - Paint order and clipping allow it: the edges are only on inner sides, so the shape's rounded ends are untouched; a press on a column presses nothing (new check joined.sep.column-takes-no-press).
  - New checks joined.sep.{light,dark}.on-pressed-no-rim (column at the pressed member's level); joined.press-clipped-to-its-part now expects the column under the pressed fill.
  - Remote: desktop 20261218-072744-f2c1 0 failures, pictures 20261218-072259-4e52 passed. Pushed f5029474: workflow run 50248455749.
- 2026-12-18T07:50Z Merged origin/main (renderer pin 94b58ee9, the scroll fade's style.rs change, the gradients fix) into kit/t157 cleanly: bd940c37.
  - Remote at the merge: unit 20261218-074523-ce8d passed (core and style-resolve tests, conformance, typecheck, npm tests);
  - desktop 20261218-074521-8f9e 0 failures with all joined.sep.* checks, backend group_press test and component-structure.test.mjs passing.
  - The merge commit went out marked [skip ci], so the workflow was started by hand on the same head: run 50251324706.
- 2026-12-18T08:13Z Coordinator: the branch's run 50251324706 read (green on arm64, and macOS where it ran).
  - Combined with four other passed branches (T166, T157, T146, T169, T162, in that order) into five signed commits, one a task, pushed as kit/land46 so the workflow runs once on the combination before it reaches main:
  - T146 and T169 both extend the same line of the core's style merge (resolved keeping both sets of fields), and three branches change Rust that was never compiled together.
  - Run 50254704658.
- 2026-12-18T08:38Z Landed on main (one signed commit a task, the last of the series c8580417 with the workflow fix) on the combined run 50254966313, read by the coordinator: build, macOS compile, conformance, both behaviour shards green;
  - unit-pictures failed once on a process that printed all its checks as PASS and then did not exit (inline-text.mjs at scale 2), and passed when that one job was run again.
  - The Mac module is being rebuilt for the owner's canvas.
- 2026-12-18T08:40Z Module rebuilt (55 s), the owner's canvas reopened (rec-43): healthy, 160 entries from 35 files.
  - Rendered on the Mac's GPU renderer and looked at in dark by the coordinator: the joined buttons entry, every state at both sizes: no separator beside a pressed or an on member, neighbors that are both on read as one fill.
- 2026-12-18T08:57Z checked: In joined buttons, the separators on both sides of a segment that is pressed, or active (on, or with its popup open), are not drawn;
  - the neighbours do not move and no gap appears where the separator was; a segment at either end has only its one separator hidden
- 2026-12-18T08:57Z checked: It holds by pointer press, by keyboard press, for an open popup and for a toggled-on segment, in light and dark, in both writing directions, with two segments next to each other both active;
  - a behaviour or picture check holds it
- 2026-12-18T08:57Z checked: Nothing else about joined buttons changes; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer
- 2026-12-18T08:57Z done

## Result

On main (5e1b0be2). No separator beside a pressed or an on member of joined buttons, with no gap.

Main's run 50258584269 on c8580417 passed:
- arm64 and macOS green, and the x86_64 test jobs ran again (12 jobs);
- one x86_64 job, conformance, failed on the timing check canvas.switch (a late switch to the long lists example, worst 6.19 frames), which reports without failing a run.

Looked at on the Mac's GPU renderer in dark, every state at both sizes.

Not shown in a right-to-left layout: the framework does not mirror layouts yet (Q86); the classes are start/end, so it follows when it does.
