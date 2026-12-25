---
id: T100
title: A cursor on any view: the cursor style
status: in-progress
owner: t100-cursor-style
area: kit
created: 2026-12-17
updated: 2026-12-25T09:52Z
parent: T093
---

## Goal

Views need the cursor style with CSS's kinds (the same list as the Wayland cursor-shape protocol), mapped to the system's cursor on each platform, so that text shows the I-beam, a splitter the resize arrows, and so on.

What exists since the resizable table columns (T191): a `cursor` prop on a view. Only the table's column edge uses it.

What is missing:
- the classes: both style compilers refuse every `cursor-*` class but `cursor-default`;
- the kinds a platform lacks: in our canvas on macOS, context-menu and vertical-text showed the plain arrow (cursor review, 2026-12-17);
- a canvas entry with every kind.

The split view's divider (T822) needs one kind.

An app names a kind and supplies no picture of its own, so image cursors are not part of this task.

The design rule that controls keep the arrow stays (kit/design/README.md): this is for text, resizing, dragging and the like, not for hover feedback on buttons.

## Done when

- [ ] The cursor classes compile and reach the backend; each kind maps to the system's cursor on macOS and to the cursor-shape protocol's shape on Linux, with the kinds a platform lacks listed.
- [ ] Text fields, selectable text, splitters and window resize edges in our components set the right kind; a canvas entry shows every kind.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:13Z Q98 (owner, 2026-12-17) bears on this task: an app built with the framework names a cursor kind and does not supply a picture, so image cursors leave this task's scope unless Q98 is answered otherwise.
- 2026-12-23T19:35Z reworded the goal; it was:
  - Found by the cursor review (2026-12-17): the framework cannot set a pointer cursor on a view.
  - The style compiler accepts only cursor-default, only a web view's surface can set one, and in our canvas on macOS the context-menu and vertical-text kinds show the plain arrow.
  - Views need the cursor style with CSS's kinds (the same list as the Wayland cursor-shape protocol), mapped to the system's cursor on each platform, so that text shows the I-beam, a splitter the resize arrows, and so on.
  - The design rule that controls keep the arrow stays (kit/design/README.md): this is for text, resizing, dragging and the like, not for hover feedback on buttons.
- 2026-12-23T19:35Z reworded the title; it was: A cursor on any view: the cursor style, and image cursors
- 2026-12-25T08:49Z assigned: t100-cursor-style
- 2026-12-25T08:49Z Handed out by the coordinator. What exists on main: the prop, the kinds and the backend's mapping; what is missing is the class in both style compilers, how a shape is inherited, and a canvas entry.
- 2026-12-25T08:49Z started
- 2026-12-25T08:51Z Plan: the cursor prop goes, the cursor-<kind> class is the one way (column edge moved to it). Finding: context-menu and vertical-text show the arrow on both platforms because the renderer's element enum lacks them; our build has Apple's private cursors off.
- 2026-12-25T08:56Z Branch kit/t100-cursor-style pushed: class in both compilers, prop gone, canvas entry, check under our compositor (part cursor-shapes), docs; the renderer patch for context-menu and vertical-text is in kit/patches/rune/proposed/, its mapping in the last commit. Node tests of the resolvers and component rules pass here; Rust not built yet.
- 2026-12-25T09:21Z Hosted run gh-51759048250: compositor check 51/52 on the patched renderer, faults each caught; two faults of mine found (the refusal's expected columns in kit-macros, a column drag released over another shape), fixed. Full kit run 51762090358 on 2f28d7b20 (today's pin, without the mapping) and hosted gh-51762115348 on the head are running.
- 2026-12-25T09:52Z On the joint tree `kit/joint-r` (0ca825699) with T1529 and T1441, on the renderer's pin with its two new shapes. The hosted job at the branch's head passed (gh-51762115348). The whole kit run of the joint tree is 51766002857.
