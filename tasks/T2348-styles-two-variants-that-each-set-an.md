---
id: T2348
title: Styles: two variants that each set an edge do not add up, and nothing says so
status: done
owner: t2330-app-icon
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
---

## Goal

A styled element with two variants that each set one edge, say the left one and the top one, draws only the last of them, without a word.

Found in T1639's preview: the frame lost one of its edges when the second variant came on.

Either the edges add up, as a person who writes the two would expect, or the build refuses the pair and says why.

## Done when

- [x] Two variants of one component that each set an edge give both edges, or the build says that they do not, in TypeScript and in Rust
- [x] The rule stands in kit/docs/component-style.md, and today's components are searched for the case

## Log

- 2026-12-28T20:58Z assigned: t2330-app-icon
- 2026-12-28T20:58Z started
- 2026-12-28T21:03Z Done with T1908 (same fault, one rule): see that task's log. Head on kit/t1908-style-parts once gh-52385071533 is read.
- 2026-12-28T21:28Z checked: Two variants of one component that each set an edge give both edges, or the build says that they do not, in TypeScript and in Rust
- 2026-12-28T21:28Z checked: The rule stands in kit/docs/component-style.md, and today's components are searched for the case
- 2026-12-28T21:29Z Accepted for the 67th build of the desktop: 363cf6eda0.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). Two variants that each set an edge are refused by the same rule, which stands in kit/docs/component-style.md.
