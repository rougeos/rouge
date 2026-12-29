---
id: T2509
title: Lock: the password's field says of itself what the administrator's question's says
status: queued
owner: t1922-typing-build
area: kit
created: 2026-12-29
updated: 2026-12-29T01:44Z
parent: T2380
---

## Goal

The password's field on the locked screen and on the sign-in screen is like the one of the question for an administrator (T2380).

- The question's field is `SecretField` in `kit/packages/lock-look`. The lock's own is `LockField`, beside it, with the glass and the button of that screen.
- What a person sees does not change.
- It begins once T2380's pieces are on main.

## Done when

- [ ] The locked screen's field and the sign-in screen's are built like the question's
- [ ] The same drawing as today, seen in the canvas pictures of both
- [ ] The program's tests check it, and it is seen red with the change taken out
