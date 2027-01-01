---
id: T2960
title: Settings: who may change the computer's name, time zone, language and keyboard
status: queued
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T05:30Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2947
---

## Goal

Settings can change four things that belong to the computer and not to one person: its name, its time zone, and the language and keyboard of the sign-in screen. Today the system refuses all four to everybody once the first setup is over.

An administrator renames the computer (D112). Who may change the other three was left open (D421).

The base gives the right by a rule of its own, as it does for networks and disks. The list of names under which an app may ask "is it really you?" is not the place for it.

## Choice

Who may change the time zone of a computer that several people use, and the language and keyboard of its sign-in screen?

These three belong to the computer, so a change counts for everybody who has an account on it. They are chosen when the computer is new. From one of the next versions on, the Settings app can change them later too, and it has to know who may.

This is not about a person's own language and keyboard. Those they can always change for themselves.

An administrator is a person who may also add and remove accounts. Whoever sets up the computer is one, and can make others one.

(1) Everybody may change the time zone. Only an administrator may change the language and keyboard of the sign-in screen. Somebody who travels with a shared laptop can set the clock right alone, and nobody changes by accident how the others type their password.
(2) Only an administrator may change any of the three. It is simple to explain. Somebody who travels and is not one sees the wrong time until an administrator helps.
(3) Everybody may change all three. Nobody has to ask. But one person can leave the sign-in screen with a keyboard on which the next one cannot find their password's keys.

I would choose answer 1. On a computer with one person there is no difference, since that person is the administrator.

In none of the three is a password asked for: none of these settings is a secret, and whoever changed one can change it back at once. The same will hold for the computer's name, which only an administrator may change, as you decided earlier. If you want a password asked for, write it with your answer.

1. Everybody the time zone, an administrator the sign-in screen's language and keyboard
2. Only an administrator, all three
3. Everybody, all three

Lean: 1

## Done when

- [ ] The owner has said who may change them, and if a password is asked
- [ ] The rule is in the image, and a check on an image shows who may and who may not
- [ ] Name, time zone, language and keyboard are changed from Settings on an image with desktop 87, and hold after a restart

## Log

- 2026-12-31T12:52Z asked: Who may change the time zone of a computer that several people use, and the language and keyboard of its sign-in screen? These three belong to the computer, so a change counts for everybody who has an account on it. They are chosen when the computer is new. From one of the next versions on, the Settings app can change them later too, and it has to know who may. This is not about a person's own language and keyboard. Those they can always change for themselves. An administrator is a person who may also add and remove accounts. Whoever sets up the computer is one, and can make others one. (1) Everybody may change the time zone. Only an administrator may change the language and keyboard of the sign-in screen. Somebody who travels with a shared laptop can set the clock right alone, and nobody changes by accident how the others type their password. (2) Only an administrator may change any of the three. It is simple to explain. Somebody who travels and is not one sees the wrong time until an administrator helps. (3) Everybody may change all three. Nobody has to ask. But one person can leave the sign-in screen with a keyboard on which the next one cannot find their password's keys. I would choose answer 1. On a computer with one person there is no difference, since that person is the administrator. In none of the three is a password asked for: none of these settings is a secret, and whoever changed one can change it back at once. The same will hold for the computer's name, which only an administrator may change, as you decided earlier. If you want a password asked for, write it with your answer. (1: Everybody the time zone, an administrator the sign-in screen's language and keyboard; 2: Only an administrator, all three; 3: Everybody, all three)
- 2026-12-31T16:40Z The rule is written on a local branch with the recommended answer; the owner's answer changes one word a line. Its table was tried outside an image: the person at the screen, an administrator, one signed in behind, one from outside, the setup and the sign-in screen. Still open: the owner's answer, and the check on an image.
- 2026-12-31T16:48Z Tried on the test PC with the rule put in for the moment, by the check that will run on images (G51): 11 of 11, three times. Without the rule it is red. A yes takes under 0.03 s.
  - The trial found one fault, now repaired: somebody made an administrator, or no longer one, was judged by what they were at their last sign-in. The rule now asks what they are at that moment.
  - Still open: the owner's answer, and G51 on a built image.
- 2027-01-01T03:03Z The rule was read from outside too; nothing in it holds image 38 back. It still waits for the owner's answer: without one it is left out of 38 when that lands.
- 2027-01-01T05:30Z Left out of image 38, since there is no answer yet: until then the system refuses these four changes to everybody, as before. Rule and check are kept whole and come with the next image after the answer.
