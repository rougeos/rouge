---
id: T2650
title: Screen reader before anyone is signed in: what the base gives the sign-in screen, setup and the installer
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T14:39Z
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

- [x] A page says how each of the six is met, with its size, and Kit agrees with it
- [x] On an image, the voice speaks at the sign-in screen after the key, and nothing of sound runs before it
- [x] The same on the installer's stick
- [x] A check shows that no sandboxed app reaches the voice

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
- 2026-12-29T21:37Z Sound and voice at sign-in and first setup are built on a work branch and pass on a virtual machine with the desktop's own calls; the installer's stick is left as a piece of its own
- 2026-12-29T21:38Z Coordinator: the first piece is read and accepted for image 31. At the sign-in screen and in first setup the voice speaks once the desktop asks for it, and nothing of sound runs before that or after it (test G50, hosted, x86_64). It plays only: no microphone, no camera, no Bluetooth.
  - Next: the same on the installer's stick, then both outside readings. Not tried yet: arm64, and how loud 60 percent is on a real computer.
- 2026-12-29T21:43Z Piece 1b and the installer's stick are on base/voice-unit: a manager that does not answer holds a screen back 2 s at most; the stick's sound and voice start from the voice's socket alone, with no new right. Trial on hosted machines next.
- 2026-12-29T22:45Z Trials: the stick's rows are green on a 1 GiB machine (installs with and without the voice talking); without the 2 s limit a screen whose manager does not answer is started again after 5.5 s, with it after 2.6 s. The setup's compositor itself then waits 5 s for that manager: for the desktop.
- 2026-12-29T23:00Z G50 passes whole (41 rows) and the stick's voice rows pass on 1 GiB, installing included. The whole I9 trial fails three rows about a killed installation, which run before any voice; a control run is under way to tell whose they are.
- 2026-12-29T23:07Z Coordinator: the voice on the installer's stick is built and its own checks pass on an image. Both outside harnesses read it now.
  - The whole installer test was red on three checks that run before any voice; a control run without this change shows whether they are its own.
- 2026-12-29T23:23Z Both outside readings of the second piece are read and judged; an agent repairs the review points now.
  - The three red rows of the whole I9 are not this branch's: a control run with the image's own stick files is red on the same three. They get a look of their own (T2622's test).
- 2026-12-29T23:26Z Review points of two readings are being repaired.
- 2026-12-30T00:02Z Repairs on the work branch pass on a trial image: both screens' rows and the stick's sound and voice rows. Longer runs follow.
- 2026-12-30T00:52Z Review points repaired on the work branch; both screens' and the stick's trial rows are green. Waits for the coordinator's reading.
- 2026-12-30T00:54Z The review points are repaired and accepted; the voice is in image 31.
  - Its tests found two more faults, also repaired: the voice could stay on after a screen's crash, and the speech program crashed when it was stopped in the middle of a sentence.
  - The rows on an installed computer and on the installer's stick pass on x86_64. The full run of image 31 covers the rest and arm64.
- 2026-12-30T02:10Z The voice on the stick starts through the pause that other services have. The pause cost a second at each start; it now holds back only a start within a second of the last one. In a trial with systemd a start then costs 10 to 30 ms, and a caller without pause still causes one a second at most. To be measured with the voice itself in image 31's full run.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z checked: A page says how each of the six is met, with its size, and Kit agrees with it
- 2026-12-30T14:39Z checked: On an image, the voice speaks at the sign-in screen after the key, and nothing of sound runs before it
- 2026-12-30T14:39Z checked: The same on the installer's stick
- 2026-12-30T14:39Z checked: A check shows that no sandboxed app reaches the voice
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). The voice speaks at the sign-in screen after its key, and on the installer's stick; no sandboxed app reaches it. How loud 60 % is, a person still has to hear.
