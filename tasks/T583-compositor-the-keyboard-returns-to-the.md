---
id: T583
title: Compositor: the keyboard returns to the parent as soon as its grabbing popup goes
status: in-progress
owner: resize corners agent
area: kit
created: 2026-12-22
updated: 2026-12-22T23:20Z
---

## Goal

Found while moving menus to surfaces of their own (T535): when a popup that holds the keyboard is destroyed, our compositor does not give the keyboard back to its parent window at once. The popup's grab ends only at the next input.

What a person would see: a menu closed with Escape leaves its window looking inactive until the next key or click, and the first input after it pays for a whole redraw of the window as it becomes active again (measured in the app's trace: 34 to 41 ms from press to view against 19 to 21 on the software GPU).

It concerns every toolkit's popups, not only ours.

The framework's side keeps a window's active look while its own popup holds the keyboard (T535); this task is the compositor's side.

## Done when

- [ ] When a grabbing popup is destroyed or dismissed, the keyboard goes back to its parent (the popup below it, or the window) in the same turn, with no input needed; a check on both painters
- [ ] A key pressed right after a menu closes reaches the window: a check that sends Escape then a letter, with no pointer event between
- [ ] Nested popups: closing the inner one gives the keyboard to the outer one, not the window
- [ ] The whole headless check passes; the README says it

## Log

- 2026-12-22T23:20Z started
