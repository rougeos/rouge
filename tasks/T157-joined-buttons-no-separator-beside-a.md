---
id: T157
title: Joined buttons: no separator beside a pressed or active segment
status: in-progress
owner: buttons agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:58Z
---

## Goal

The owner, 2026-12-18: "On joined buttons: hide separators on sides of a pressed or activated button (without a gap)."

## Done when

- [ ] In joined buttons, the separators on both sides of a segment that is pressed, or active (on, or with its popup open), are not drawn; the neighbours do not move and no gap appears where the separator was; a segment at either end has only its one separator hidden
- [ ] It holds by pointer press, by keyboard press, for an open popup and for a toggled-on segment, in light and dark, in both writing directions, with two segments next to each other both active; a behaviour or picture check holds it
- [ ] Nothing else about joined buttons changes; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T06:50Z started
- 2026-12-18T06:50Z Finding: the pressed case needs a new mechanism. A separator sits between two segments; the style layer's only press-following state is group-active, which follows ancestors only (backend group_press.rs registers a member with the groups being built around it), and peer-* is refused by both resolvers ('sibling state is not available'). Nesting segments to make the separator a descendant of both neighbours would also hide farther separators (a member follows every group around it) and nest buttons in the accessibility tree, so it is not an option. The active cases (on, popup open) are known in React and need nothing new. Proposal sent to the coordinator before building: a sibling variant, see the report.
- 2026-12-18T06:50Z blocked: Waiting on the coordinator: approve the smallest mechanism for a separator to follow a neighbour's press (a core style state plus its backend half), or choose another.
- 2026-12-18T06:50Z blocked: Waiting on the coordinator: approve the smallest mechanism for a separator to follow a neighbour's press, or choose another
- 2026-12-18T06:50Z blocked: Waiting on the coordinator to approve the smallest mechanism for a separator to follow a neighbour's press, or to choose another
- 2026-12-18T06:52Z unblocked
- 2026-12-18T06:53Z Approved: adjacent-active: sibling variant. Branch kit/t157 from origin/main (a1630376); starting the implementation.
- 2026-12-18T06:58Z Implemented adjacent-active: (core adjacent_press, TS and Rust resolvers + conformance lines, backend registration with immediate sibling groups in group_press.rs/view.rs), JoinedButtons separators (members are groups; transparent beside a pressed one; not drawn beside one on; continuous fill between two on), canvas states, behaviour checks joined.sep.* (light and dark, pointer, Space, open, two on, boxes unmoved). Rust change in core and backend: macOS type-check and Mac module rebuild needed at landing. Remote runs started: unit 20261218-065838-f56a, build+desktop behaviour 20261218-065840-aee6 (commit 4cb537ac, pushed with [skip ci]).
