---
id: T2610
title: Screen reader: the locked screen, sign-in and the administrator's question say where the keyboard is
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T15:24Z
parent: T2602
---

## Goal

These screens draw which control the keyboard is on, and never tell it to the accessibility bus. A person who cannot see hears nothing: not the question, not the field, not Cancel and Restart.

From the audit of 2026-12-29 (T2602), rows 1 and 2: the worst faults of the desktop.

## Done when

- [x] On the locked screen, at sign-in and in the administrator's question a reader hears whose password is asked, the field and each button as the keyboard reaches it, and why a try failed
- [x] No letter, length or part of a password is told on the accessibility bus, shown by a check that is red when it is
- [x] Heard with Orca on a hosted machine, and a check of what has the focus is red without the change

## Log

- 2026-12-29T12:10Z started
- 2026-12-29T12:15Z Cause: the two programs only draw where the keys are, and their surfaces never have the keyboard, so a reported focus is not heard. Branch kit/t2610-reader-focus 40637c9a07 tells it as announcements from one place; hosted jobs gh-52518502951 (arm64) and gh-52518530396 (x86_64) started.
- 2026-12-29T12:37Z First jobs: Orca 50.3 speaks each stop; a modal menu hid the live region, so the words now go through the renderer's announcer (94fac48427). Jobs gh-52522090523 gh-52522116544.
- 2026-12-29T13:09Z Green on arm64 and x86_64 (gh-52524094337, gh-52524120630): units 65/0, kit-core 726/0, question 11/0, lock 43/0, signIn 38/0, between 11/0, moves 16/0; faults seen red. Orca 50.3 speaks the question as it appears and each stop. Pushed; ready for review.
- 2026-12-29T13:12Z Read by the coordinator and accepted for the 73rd build (kit/t2610-reader-focus, 98f5444fd6); the 72nd is already cut.
  - The locked screen, sign-in and the administrator's question say in words where the keys are. Orca 50.3 speaks the question as it appears and each stop. After the first letter of a password nothing more goes to the accessibility bus; that check was seen red with the fault put back.
  - Left: Orca at the sign-in screen and in the menus of the bar, and the Orca that the image ships (51.2).
- 2026-12-29T13:12Z assigned: kit-coordinator
- 2026-12-29T15:23Z checked: On the locked screen, at sign-in and in the administrator's question a reader hears whose password is asked, the field and each button as the keyboard reaches it, and why a try failed
- 2026-12-29T15:23Z checked: On the locked screen, at sign-in and in the administrator's question a reader hears whose password is asked, the field and each button as the keyboard reaches it, and why a try failed
- 2026-12-29T15:23Z checked: On the locked screen, at sign-in and in the administrator's question a reader hears whose password is asked, the field and each button as the keyboard reaches it, and why a try failed
- 2026-12-29T15:23Z done
- 2026-12-29T15:24Z checked: On the locked screen, at sign-in and in the administrator's question a reader hears whose password is asked, the field and each button as the keyboard reaches it, and why a try failed
- 2026-12-29T15:24Z checked: No letter, length or part of a password is told on the accessibility bus, shown by a check that is red when it is
- 2026-12-29T15:24Z checked: Heard with Orca on a hosted machine, and a check of what has the focus is red without the change

## Result

On main with the 73rd build (038043d043). The locked screen, sign-in and the administrator's question say in words where the keys are; nothing of a password goes to the accessibility bus. Heard with the real reader for the question; the sign-in screen is heard once an image has the reader (T2602).
