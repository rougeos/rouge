---
id: T890
title: Compositor: the rule for a further menu asks whose grab it is, not who has the focus
status: queued
owner: t616-emoji-picker
area: kit
created: 2026-12-23
updated: 2026-12-23T15:30Z
parent: T876
---

## Goal

Menus must be judged by who holds the keyboard, so that the emoji picker can hold it while the app in front keeps the focus.

Today, when the keyboard is held, the compositor takes the client that has its focus for the one that holds it. It then lets that client open a further menu with any serial.

That is true of every grab there is today. The picker (T876) is the first where it is not: the app in front could open a menu by itself, end the picker and take the keys that follow.

The kit coordinator, 2026-12-23: a small change of its own, before the picker, with its test seen to fail first.

## Done when

- [ ] A client that has the focus of a keyboard held by something else is refused a menu that holds the keyboard; the test was seen to fail on today's rule
- [ ] Nested menus of the client that does hold the grab open as today, and the compositor's popup checks pass
- [ ] The compositor's full check is green on the branch's head
