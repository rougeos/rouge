---
id: T154
title: Style: border-s and border-e are accepted (today border-e is refused and dividers are written border-r)
status: done
owner: t154-logical-borders
area: kit
created: 2026-12-18
updated: 2026-12-24T07:44Z
---

## Goal

Found while writing the code examples (T148): the style compiler refuses the class border-e (and its start counterpart was not tried), so a divider at the end edge has to be written border-r, against our own rule that classes name start and end, never left and right.

Every logical border class a developer would expect (border-s, border-e, with widths and colors, and the rounded-s/-e family if it has the same gap) is accepted by both compilers (TypeScript and Rust),

mirrors in a right-to-left layout, and the components and prototypes that wrote border-l or border-r for a start or end edge are moved to the logical class.

## Done when

- [x] Both style compilers accept the logical border classes with the same output, held by the conformance list; a right-to-left picture shows the edge on the other side
- [x] Uses of border-l and border-r that mean start or end are replaced in kit/; the code examples and the developer-experience notes no longer list it
- [x] The workflow run read by the coordinator; landed on main

## Log

- 2026-12-24T05:22Z assigned: t154-logical-borders
- 2026-12-24T05:22Z started
- 2026-12-24T05:26Z Finding: no style field is needed. The renderer swaps a right-to-left element's left and right sides and corners, as for padding, so the logical classes are the left/right ones under another name, in both compilers. Kit has no way yet to set a direction on an element (Q86), so the right-to-left picture is from a backend test.
  - Committed 3518304c6 on kit/t154-logical-borders; hosted job gh-51517615131.
- 2026-12-24T05:31Z Hosted job gh-51518017972 passed at 3254bbd06: style TS 40 + 37, backend-rune 64 (two new pixel tests), both seen to fail without the parent's direction. Job gh-51517615131: style-resolve and kit-macros tests, typecheck, conformance 845 of 845 lines and 81 components; both new compiler tests failed with main's compilers. Kit run started by hand for the pictures.
- 2026-12-24T05:54Z Kit run 51518441612 passed on 3254bbd06: every arm64 job and macOS; x86_64 not run (nothing architecture-specific). Reported to the coordinator for landing.
- 2026-12-24T05:54Z checked: Both style compilers accept the logical border classes with the same output, held by the conformance list; a right-to-left picture shows the edge on the other side
- 2026-12-24T05:54Z checked: Uses of border-l and border-r that mean start or end are replaced in kit/; the code examples and the developer-experience notes no longer list it
- 2026-12-24T05:57Z Read whole by the coordinator with the full run 51518441612 (arm64 and macOS: 0 FAIL, 55 stages, no wait at its bound; x86_64 not run) and its right-to-left picture. Accepted at 3254bbd069, goes into the next batch.
- 2026-12-24T07:44Z checked: The workflow run read by the coordinator; landed on main
- 2026-12-24T07:44Z done

## Result

On main in ea3d405b7; kit run 51534947132 and desktop run 51534951840, read job by job.
