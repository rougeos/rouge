---
id: T2588
title: Sign-in screen: no microphone sign where nobody is signed in
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T14:39Z
---

## Goal

At the sign-in screen, with nobody signed in, the gray microphone sign stands beside the bar all the time ("Microphone use not known"). It was seen on the test computer with the 24th image.

The user that draws this screen has no sound server and no permissions service, so the answer can never be known there. A person reads the sign as "something may be listening".

Where no session is in front, there is no sign. On the locked screen of a signed-in person it stays as it is.

## Done when

- [x] The sign-in screen with nobody signed in shows no microphone sign, whatever the recording state says
- [x] The locked screen of a signed-in person shows it as before, also where the answer is not known
- [x] Checked on both processors, and seen to fail without the change

## Log

- 2026-12-29T10:46Z started
- 2026-12-29T10:47Z Commit 441a66c88c on kit/sign-in-mic: no sign only where the sign-in list has people and all are signed out; otherwise as before. Hosted checks started: gh-52504232929 (arm64), gh-52504245017 (x86_64).
- 2026-12-29T12:01Z Verified at 4a760192f0, arm64 and x86_64.
  - Sign-in check: 37 pass, 0 fail (gh-52513869381, gh-52513879412); red without the change, and red with the sign hidden at every sign-in screen.
  - Locked screen: 43 pass, 0 fail, red with the sign hidden there (gh-52504891249, gh-52504902099, same program code).
  - With somebody signed in behind, or closing, opening or unknown, the sign-in screen keeps 'not known'; also with no list of people.
  - Ready for the coordinator.
- 2026-12-29T12:01Z checked: The sign-in screen with nobody signed in shows no microphone sign, whatever the recording state says
- 2026-12-29T12:01Z checked: The locked screen of a signed-in person shows it as before, also where the answer is not known
- 2026-12-29T12:01Z checked: Checked on both processors, and seen to fail without the change
- 2026-12-29T12:01Z Read by the coordinator and accepted for the 72nd build (kit/sign-in-mic, 4a760192f0), with one change made at the join.
  - The change: with nobody signed in, only the gray sign 'not known' is hidden. A sign that something is recording is always shown, also there. The first item of the list said 'whatever the recording state says', which was too wide.
  - With several people, the sign stays as soon as one of them may still be signed in. To be seen on the test PC.
- 2026-12-29T12:01Z assigned: kit-coordinator
- 2026-12-29T14:08Z done
- 2026-12-30T14:39Z Test computer, image 31: the gray sign stands at the sign-in screen there. As decided: that test image signs a user in by itself in the background, and the sign stays while somebody may be signed in. The locked screen had none.

## Result

On main with the 72nd desktop build (5d1470103d). The gray sign 'not known' is hidden while nobody is signed in; a sign that something records always shows.
