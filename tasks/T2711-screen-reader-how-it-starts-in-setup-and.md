---
id: T2711
title: Screen reader: how it starts in setup and on the installer's stick
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T04:25Z
parent: T2603
---

## Goal

The screen reader itself runs in the first setup of a computer and in the installer on the stick, turned on by its two keys (the owner on T2603, 2026-12-30). This is the base's half; the screens and the keys are T2710.

Setup has a service manager of its own. The stick has none, so there the reader is started the way the voice already is: by a connection to a socket.

## Done when

- [ ] In first setup the compositor starts and stops the reader in its own user manager, and nothing of it is left when setup is over
- [ ] On the stick the compositor starts it by connecting and ends it by closing, without a right given to anybody
- [ ] At the sign-in screen it cannot be started
- [ ] The reader reads a form with a list, a field and a password on both screens in a test, and the password is in nothing it says or logs
- [ ] Its memory is measured on a stick started with 1 GiB, and its size in the image is written down

## Log

- 2026-12-30T03:37Z started
- 2026-12-30T03:39Z Names of the stick's sockets and environment are settled for the desktop (not yet built)
- 2026-12-30T03:41Z Work branch base/reader-setup started (local only); writing the units
- 2026-12-30T04:03Z First setup and sign-in rows pass on an arm64 machine, each new rule seen red; next the installer's stick
- 2026-12-30T04:25Z Waiting for the build slot to make the trial stick
