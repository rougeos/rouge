---
id: T1967
title: The lock key is heard with every keyboard layout
status: in-progress
owner: t1967-lock-key
area: kit
created: 2026-12-27
updated: 2026-12-27T07:28Z
parent: T1939
---

## Goal

The key that locks the screen (Control-Command-Q) works whatever keyboard layout the person has, also one without Latin letters.

It is a small piece of the compositor's part of several people signed in at once (piece 5 of the page), and can land before the rest.

## Done when

- [ ] Control-Command-Q locks the screen with each keyboard layout the system offers, tried with Russian and Greek among them
- [ ] A check on a layout without Latin letters, seen failing first

## Log

- 2026-12-27T07:24Z assigned: t1967-lock-key
- 2026-12-27T07:26Z started
- 2026-12-27T07:26Z Branch kit/t1967-lock-key from origin/main. Read the key filter and the keymap code; plan sent to kit-coordinator: the lock key is heard with every keyboard layout.
- 2026-12-27T07:28Z Commit 4f1fa8439 on kit/t1967-lock-key: the lock key is heard with every keyboard layout. A unit test over every layout and variant of the system's list, and a headless step keyboard_lock_key. Started two hosted jobs (arm64, x86_64) and one job on the build machine.
