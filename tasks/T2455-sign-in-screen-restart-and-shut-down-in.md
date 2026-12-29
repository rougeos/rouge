---
id: T2455
title: Sign-in screen: Restart and Shut Down in its bar
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T21:40Z
blocked: The base's part: its service answers only the person at the screen, and the sign-in screen asks before there is one. It is placed with T878's second stage, after T1940. A menu that always fails is not shown.
parent: T1276
---

## Goal

At the sign-in screen nobody can restart the computer or shut it down. The bar there has no power menu, and the compositor refuses a start.

At a person's locked screen it works since T2219: the compositor asks first, and the desktop's program does it through the leave service. The sign-in screen has no desktop's program, so there is nobody to do it.

The design page wants it (`desktop/compositor/docs/proposals/lock-and-sign-in.md`, section 8). With others signed in, the sign-in screen asks for an administrator (D422).

**What the base has to give (area os)**

- The leave service answers a program of the sign-in screen. Today it answers the person at the screen alone: a session of the class `greeter` gets `NotAllowed` (`os/services/leave/src/tests.rs`, `only_the_person_at_the_screen`).
- Which program there may ask. The sign-in screen's session holds the compositor and the program that draws the screen.
- The administrator's password for a restart with others signed in: the second stage of T878. Until then the screen can only say that others are signed in.
- Whether Sleep is offered there, and by which call.

**What the desktop does (area kit)**

- The compositor's list (`desktop/compositor/src/leave.rs`) counts at the sign-in screen too, with its question and its sentences.
- The bar has the menu there, and Tab reaches it. Today Tab opens no bar at the sign-in screen.
- No name of a person in a sentence, but where D422 has the question name who is signed in.

## Done when

- [ ] At the sign-in screen the bar has Restart and Shut Down, by the pointer and by the keys
- [ ] They go by the leave service, which answers the sign-in screen and nobody else more than today
- [ ] With others signed in it asks for an administrator (D422), or says that others are signed in until that is built
- [ ] Each has a line in the check, seen to fail once

## Log

- 2026-12-28T19:44Z The base's part is placed: with the second stage of T878 (an administrator's password in the leave service), which starts once several people signed in at once (T1940) is on main.
- 2026-12-28T21:40Z Read on today's main, before building: the leave service still answers the person at the screen alone, so a menu at the sign-in screen would offer two things that always fail. The desktop's half waits for the base's (second stage of T878, after T1940).
- 2026-12-28T21:40Z blocked: The base's part: its service answers only the person at the screen, and the sign-in screen asks before there is one. It is placed with T878's second stage, after T1940. A menu that always fails is not shown.
- 2026-12-28T21:40Z The base would let these two in earlier, on their own: its service answers the sign-in screen's own user for the two orders while that screen is in front, and asks for an administrator where somebody else is signed in. At the earliest with the twenty-fourth image. The words of the interface come first.
