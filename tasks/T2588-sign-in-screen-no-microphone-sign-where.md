---
id: T2588
title: Sign-in screen: no microphone sign where nobody is signed in
status: in-progress
owner: sign-in-mic
area: kit
created: 2026-12-29
updated: 2026-12-29T10:47Z
---

## Goal

At the sign-in screen, with nobody signed in, the gray microphone sign stands beside the bar all the time ("Microphone use not known"). It was seen on the test computer with the 24th image.

The user that draws this screen has no sound server and no permissions service, so the answer can never be known there. A person reads the sign as "something may be listening".

Where no session is in front, there is no sign. On the locked screen of a signed-in person it stays as it is.

## Done when

- [ ] The sign-in screen with nobody signed in shows no microphone sign, whatever the recording state says
- [ ] The locked screen of a signed-in person shows it as before, also where the answer is not known
- [ ] Checked on both processors, and seen to fail without the change

## Log

- 2026-12-29T10:46Z started
- 2026-12-29T10:47Z Commit 441a66c88c on kit/sign-in-mic: no sign only where the sign-in list has people and all are signed out; otherwise as before. Hosted checks started: gh-52504232929 (arm64), gh-52504245017 (x86_64).
