---
id: T2775
title: Image: oxc-parser and magic-string as the desktop's Build 82 has them
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T04:20Z
parent: T2706
---

## Goal

Two tools that build the desktop's apps are pinned twice: in the desktop's own packages and in the image. The desktop's Build 82 moves them (T2704), so the image has to move with it. Until then the desktop's checks would test other versions than the image builds with.

- oxc-parser 0.163.0 to 0.164.0. It gives the import and export records only when asked; ours does not read them.
- magic-string 1.5.0 to 1.5.3.

## Done when

- [ ] oxc-parser 0.164.0 and magic-string 1.5.3 are pinned by their sums, and the image's framework and apps build with them on both processors
- [ ] They land in the same image as the desktop's Build 82, and not before it

## Log

- 2026-12-30T10:38Z started
- 2026-12-30T10:44Z Pins prepared on base/tools-82; oxc-parser's refs come from a hosted bst source track (run 52733179388). Trial builds with Build 82's desktop sources started on x86_64 and arm64; Node is its official binary there, to fit the hosted limit.
- 2026-12-30T11:22Z Commit 0584e67585 on base/tools-82 (pushed, not merged). oxc-parser, npm-packages and apps/files built with Build 82's desktop sources on x86_64 (run 52733577686) and arm64 (run 52733581013), Node being its official binary in the trial. check-sources 48 passed, 0 failed. To land only with Build 82.
- 2026-12-30T11:23Z Read by the coordinator: 0584e67585. Both tools build from source on both processors with the desktop's Build 82, and Files builds with them. It lands in the image that takes Build 82, not before.
- 2026-12-31T04:20Z Coordinator: on main with image 34 (7ce0fed8bb). main's own full run is going (52900441777); it is closed when that is green and what is left on its list is seen.
