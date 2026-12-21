---
id: T100
title: A cursor on any view: the cursor style, and image cursors
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-18T00:13Z
parent: T093
---

## Goal

Found by the cursor review (2026-12-17): the framework cannot set a pointer cursor on a view.

The style compiler accepts only cursor-default, only a web view's surface can set one, and in our canvas on macOS the context-menu and vertical-text kinds show the plain arrow.

Views need the cursor style with CSS's kinds (the same list as the Wayland cursor-shape protocol), mapped to the system's cursor on each platform, so that text shows the I-beam, a splitter the resize arrows, and so on.

The design rule that controls keep the arrow stays (kit/design/README.md): this is for text, resizing, dragging and the like, not for hover feedback on buttons.

## Done when

- [ ] The cursor classes compile and reach the backend; each kind maps to the system's cursor on macOS and to the cursor-shape protocol's shape on Linux, with the kinds a platform lacks listed.
- [ ] Text fields, selectable text, splitters and window resize edges in our components set the right kind; a canvas entry shows every kind.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:13Z Q98 (owner, 2026-12-17) bears on this task: an app built with the framework names a cursor kind and does not supply a picture, so image cursors leave this task's scope unless Q98 is answered otherwise.
