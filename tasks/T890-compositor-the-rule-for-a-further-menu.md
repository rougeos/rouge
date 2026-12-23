---
id: T890
title: Compositor: the rule for a further menu asks whose grab it is, not who has the focus
status: done
owner: t616-emoji-picker
area: kit
created: 2026-12-23
updated: 2026-12-23T16:54Z
parent: T876
---

## Goal

Menus must be judged by who holds the keyboard, so that the emoji picker can hold it while the app in front keeps the focus.

Today, when the keyboard is held, the compositor takes the client that has its focus for the one that holds it. It then lets that client open a further menu with any serial.

That is true of every grab there is today. The picker (T876) is the first where it is not: the app in front could open a menu by itself, end the picker and take the keys that follow.

The kit coordinator, 2026-12-23: a small change of its own, before the picker, with its test seen to fail first.

## Done when

- [x] A client that has the focus of a keyboard held by something else is refused a menu that holds the keyboard; the test was seen to fail on today's rule
- [x] Nested menus of the client that does hold the grab open as today, and the compositor's popup checks pass
- [x] The compositor's full check is green on the branch's head

## Log

- 2026-12-23T15:56Z started
- 2026-12-23T15:56Z Pushed as kit/t890-menu-rule, two commits: the check, then the rule. A hosted run first runs the check on today's rule, where it must fail, then on the new one.
- 2026-12-23T16:02Z The check fails on today's rule: a client with the focus gets its menu, with no serial at all and with its click's. On the new rule it passes, with the submenus, the menus' keyboard, first clicks, activation and window modes: 0 failed (hosted run 51374957564, one renderer).
  - The compositor's full check runs on the head now (51376274850).
- 2026-12-23T16:13Z checked: A client that has the focus of a keyboard held by something else is refused a menu that holds the keyboard; the test was seen to fail on today's rule
- 2026-12-23T16:13Z checked: Nested menus of the client that does hold the grab open as today, and the compositor's popup checks pass
- 2026-12-23T16:13Z checked: The compositor's full check is green on the branch's head
- 2026-12-23T16:13Z The compositor's full check is green on cd0b757c8 (run 51376274850): 0 failed in all parts, the new check on both renderers. Ready for the coordinator to read and land.
- 2026-12-23T16:54Z done

## Result

On main with 829a6291c. Read by the coordinator: kit run 51380399829 (arm64 and macOS), desktop run 51382890128; the landed tree is the tested one.
