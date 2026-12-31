---
id: T2807
title: Desktop: a session that has just started always takes the pointer and the keys
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
---

## Goal

Seen once on the test computer with image 31. A session was started while the sign-in screen was in front, and came to the front a second later. Its desktop was drawn, the clock went on and two windows opened, but for over two minutes no click, no key and no move of the pointer did anything.

Locking the screen and unlocking it brought everything back. The same steps had worked before, so it does not happen each time.

The computer itself had delivered the clicks and keys, and the compositor had read them.

## Done when

- [ ] The cause is shown by a check that fails without the repair
- [ ] A session started behind the sign-in screen takes the first click and the first key, many times in a row
- [x] The control socket says who takes the input now, so that a next time is an answer

## Log

- 2026-12-30T19:28Z started
- 2026-12-30T19:32Z The finding is withdrawn by the base system's coordinator: the desktop was not at fault.
  - The test computer's remote control sends positions, not movements, and Linux leaves out a position that has not changed. Every click named the spot where the pointer had been before the session started, so it landed in the middle of the new desktop. A click a few points beside it worked each time. A mouse or a trackpad is not touched by this.
  - What stays in this task: the control socket says who takes the input now. If it is small, a pointer of that kind also starts where the device says it is.
- 2026-12-30T19:34Z Control-socket line built on kit/dead-input (8dc348fa0c): {"cmd":"input"} says who takes the pointer and the keys, since when, and the states. Hunt stopped on the coordinator's word. Checks running on hosted arm64 and x86_64.
- 2026-12-30T20:21Z checked: The control socket says who takes the input now, so that a next time is an answer
- 2026-12-30T20:21Z Done on kit/dead-input (2bd3beacab), ready for review.
  - {"cmd":"input"} on the control socket says who takes the pointer and the keys, since when, and every state that holds input. It only reads and says no typed text.
  - Hosted arm64 and x86_64: clippy (three builds) and 810 unit tests passed at 8dc348fa0c; the new check passed 8 of 8, three rounds each, at 2bd3beacab (only the check's file differs).
  - Not built: starting the pointer at an absolute device's position. libinput gives a position only with an event, not at open.
- 2026-12-30T20:21Z assigned: kit-coordinator
- 2026-12-30T20:21Z Read and accepted; joined into the 82nd build's branch.
  - The first two items rested on the finding that was withdrawn: there is no cause to show, and a mouse or a trackpad was never affected.
  - A pointer that starts where a remote control says it is was left out: the input library cannot be asked for it.
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
