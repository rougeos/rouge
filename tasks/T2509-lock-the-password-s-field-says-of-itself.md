---
id: T2509
title: Lock: the password's field says of itself what the administrator's question's says
status: in-progress
owner: t1922-typing-build
area: kit
created: 2026-12-29
updated: 2026-12-29T03:21Z
parent: T2380
---

## Goal

The password's field on the locked screen and on the sign-in screen is like the one of the question for an administrator (T2380).

- The question's field is `SecretField` in `kit/packages/lock-look`. The lock's own is `LockField`, beside it, with the glass and the button of that screen.
- What a person sees does not change.
- It begins once T2380's pieces are on main.

## Done when

- [x] The locked screen's field and the sign-in screen's are built like the question's
- [x] The same drawing as today, seen in the canvas pictures of both
- [ ] The program's tests check it, and it is seen red with the change taken out

## Log

- 2026-12-29T02:53Z started
- 2026-12-29T02:53Z `LockField` is `SecretField` with the button for Return at its end, on `kit/t2509-lock-field`, over the 69th's joint tree.
  - Going on arm64: types, the program's tests, and every picture of the program now against before (gh-52436634041); the real program's parts lock, sign-in and question (gh-52436652612). Each ends with the field as it was, which has to be red.
- 2026-12-29T03:21Z Green on arm64 (gh-52436634041): types and the program's tests. All 150 pictures of the program are the same as before the change, pixel for pixel.
  - With the field as it was the new test is red.
  - The real program's job (gh-52436652612) has waited for a machine since 02:54Z.
- 2026-12-29T03:21Z checked: The locked screen's field and the sign-in screen's are built like the question's
- 2026-12-29T03:21Z checked: The same drawing as today, seen in the canvas pictures of both
