---
id: T100
title: A cursor on any view: the cursor style
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-23T19:35Z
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
