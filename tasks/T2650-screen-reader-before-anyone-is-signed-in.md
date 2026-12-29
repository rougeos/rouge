---
id: T2650
title: Screen reader before anyone is signed in: what the base gives the sign-in screen, setup and the installer
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T20:07Z
---

## Goal

A blind person can sign in, set up the computer and install the system alone (D478). The desktop's plan is T2603; this task is the base's half. It is for an image after the thirty-first.

What the desktop's coordinator asks for (2026-12-29):

- At sign-in and in first setup, the sound server and the voice start when the compositor asks, and stop again. With the reader off nothing of sound runs, as today. Playing only: no microphone, camera or Bluetooth.
- On the installer's stick, which has no manager of a person's services, the same as services of the system.
- A volume that can be heard when nobody is signed in.
- No app in a sandbox reaches the voice's socket, with a check.
- One small place that keeps "the reader is on" over a restart, readable at sign-in.
- Reader and voice in the product images, not in the test images alone.

The coordinator's view on setup and the installer: try the reader Orca itself there first, since nobody's data is on those screens. The sign-in and the locked screen keep words of their own.

## Done when

- [ ] A page says how each of the six is met, with its size, and Kit agrees with it
- [ ] On an image, the voice speaks at the sign-in screen after the key, and nothing of sound runs before it
- [ ] The same on the installer's stick
- [ ] A check shows that no sandboxed app reaches the voice

## Log

- 2026-12-29T19:34Z Kit's list of what the voice must never say is written: end of section 4 of kit/docs/proposals/speech-before-sign-in.md, on kit/joint-76.
  - Seven places where a secret is typed or shown, four kinds of system question, and a test for each.
  - Two touch us: the password fields of first setup, and the new recovery key, which is read out only when the person goes to it.
  - Kit asks the owner about the reader itself in setup and the installer, as that changes D478.
- 2026-12-29T20:05Z started
- 2026-12-29T20:05Z A page with the proposal for all six points and their cost is written; nothing is built. It waits for the coordinator's read and the desktop's agreement.
- 2026-12-29T20:06Z The page is read and with the desktop's coordinator. Next is its yes, then the first piece: sound and voice on the compositor's word, with a check on sandboxed apps.
- 2026-12-29T20:07Z First piece of the build taken up: sound and voice at sign-in and first setup on the compositor's word, with the check on sandboxed apps
- 2026-12-29T20:07Z The desktop's coordinator agrees with the page. The first piece is being built: sound and voice on the compositor's word at the sign-in screen and in first setup.
  - What comes before the system has started has no voice in version 1; that is written into D478 as a known gap.
