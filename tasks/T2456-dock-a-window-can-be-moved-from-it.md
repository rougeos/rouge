---
id: T2456
title: Dock: a window can be moved from it
status: in-progress
owner: t2395-grid-frame
area: kit
created: 2026-12-28
updated: 2026-12-29T00:15Z
parent: T780
---

## Goal

A person can move a window from the dock, also one whose app has stopped answering.

This is decided (D202, 2026-12-21). The owner's words then: "I think we should at least do C (let dock + window overview move the window), and maybe let stuck windows be moved anywhere in the window."

Today the dock's menus have nothing for it. A window can be moved by its frame, and by a drag anywhere in it while its app does not answer.

To be proposed first: which line of the menu begins it, and how the window then follows the pointer or the arrow keys until a press.

## Done when

- [ ] A window can be moved from the dock, also when its app has stopped answering
- [ ] How it looks and what the line is called is seen by the owner

## Log

- 2026-12-29T00:00Z The proposal is with the coordinator: a line "Move Window" in an app's menu in the dock, for the window used last.
  - The window comes to the front and the pointer goes to its top edge and holds it. A press or Return puts it down, Escape puts it back, the arrow keys move it.
  - The drag that exists does the rest and asks nothing of the app. It lacks a form without a held button, the keys, and the dock's word for it.
  - Nothing is built before the answer. The owner would settle the line's name and that the pointer goes to the window.
- 2026-12-29T00:05Z assigned: t2395-grid-frame
- 2026-12-29T00:05Z The proposal is taken: the line is called Move Window, and the pointer goes to the window. Both can be changed after the owner has seen it. It is built for the sixty-ninth.
- 2026-12-29T00:15Z started
