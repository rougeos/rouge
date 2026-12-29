---
id: T1680
title: Windows: an app that asks to draw its own title bar and draws none
status: in-progress
owner: t2395-grid-frame
area: kit
created: 2026-12-26
updated: 2026-12-29T01:21Z
---

## Goal

An app of another maker, seen on the test machine on 2026-12-26, tells the desktop that it draws its own title bar and then draws none. Its window has no bar and no buttons at all.

The owner, 2026-12, on title bars drawn by the desktop: "Decision: yes, support server side decorators. And we will need an option for apps that don't support it so that they can't get stuck."

Most apps that say this do draw something, so our frame around all of them would give two title bars. The compositor cannot see from the outside whether an app drew one.

Ways to look at: a command in the menu bar's window menu that puts our frame around this app's windows and is remembered; a list of apps that are known to draw none; the frame for every app of a kind that has no buttons of its own.

## Done when

- [ ] What a person can do today with such a window is written down from a trial: move it, close it, minimize it, by the keys and from the menu bar
- [ ] The owner has chosen between the ways that remain, with a preview
- [ ] A window that draws nothing of its own can always be moved and closed with the pointer alone, shown by a check with a small client

## Log

- 2026-12-29T01:14Z assigned: t2395-grid-frame
- 2026-12-29T01:19Z started
- 2026-12-29T01:21Z The trial runs on a hosted machine (gh id in the next entry): the desktop as it ships, a small client that says it draws its own title bar and draws none, and beside it the same client with our frame.
  - Each way is tried on both: the pointer alone, the dock's menu, the menu bar, the keys, full screen, and an app that has stopped.
