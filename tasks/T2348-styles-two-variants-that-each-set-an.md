---
id: T2348
title: Styles: two variants that each set an edge do not add up, and nothing says so
status: in-progress
owner: t2330-app-icon
area: kit
created: 2026-12-28
updated: 2026-12-28T20:58Z
---

## Goal

A styled element with two variants that each set one edge, say the left one and the top one, draws only the last of them, without a word.

Found in T1639's preview: the frame lost one of its edges when the second variant came on.

Either the edges add up, as a person who writes the two would expect, or the build refuses the pair and says why.

## Done when

- [ ] Two variants of one component that each set an edge give both edges, or the build says that they do not, in TypeScript and in Rust
- [ ] The rule stands in kit/docs/component-style.md, and today's components are searched for the case

## Log

- 2026-12-28T20:58Z assigned: t2330-app-icon
- 2026-12-28T20:58Z started
