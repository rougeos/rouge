---
id: T154
title: Style: border-s and border-e are accepted (today border-e is refused and dividers are written border-r)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T06:43Z
---

## Goal

Found while writing the code examples (T148): the style compiler refuses the class border-e (and its start counterpart was not tried), so a divider at the end edge has to be written border-r, against our own rule that classes name start and end, never left and right.

Every logical border class a developer would expect (border-s, border-e, with widths and colors, and the rounded-s/-e family if it has the same gap) is accepted by both compilers (TypeScript and Rust),

mirrors in a right-to-left layout, and the components and prototypes that wrote border-l or border-r for a start or end edge are moved to the logical class.

## Done when

- [ ] Both style compilers accept the logical border classes with the same output, held by the conformance list; a right-to-left picture shows the edge on the other side
- [ ] Uses of border-l and border-r that mean start or end are replaced in kit/; the code examples and the developer-experience notes no longer list it
- [ ] The workflow run read by the coordinator; landed on main
