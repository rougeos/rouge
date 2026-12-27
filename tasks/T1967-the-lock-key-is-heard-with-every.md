---
id: T1967
title: The lock key is heard with every keyboard layout
status: done
owner: t1967-lock-key
area: kit
created: 2026-12-27
updated: 2026-12-27T10:41Z
parent: T1939
---

## Goal

The key that locks the screen (Control-Command-Q) works whatever keyboard layout the person has, also one without Latin letters.

It is a small piece of the compositor's part of several people signed in at once (piece 5 of the page), and can land before the rest.

## Done when

- [x] Control-Command-Q locks the screen with each keyboard layout the system offers, tried with Russian and Greek among them
- [x] A check on a layout without Latin letters, seen failing first

## Log

- 2026-12-27T07:24Z assigned: t1967-lock-key
- 2026-12-27T07:26Z started
- 2026-12-27T07:26Z Branch kit/t1967-lock-key from origin/main. Read the key filter and the keymap code; plan sent to kit-coordinator: the lock key is heard with every keyboard layout.
- 2026-12-27T07:28Z Commit 4f1fa8439 on kit/t1967-lock-key: the lock key is heard with every keyboard layout. A unit test over every layout and variant of the system's list, and a headless step keyboard_lock_key. Started two hosted jobs (arm64, x86_64) and one job on the build machine.
- 2026-12-27T07:48Z Head 240a62062 on kit/t1967-lock-key: the lock key is heard with every keyboard layout.
  - The key is the one that types q; where no key types q without a modifier, it is the one where the American layout has Q.
  - Hosted arm64 (gh-52076245626) and x86_64 (gh-52076250600): unit tests 471 passed (594 layouts and variants), clippy clean, headless steps 370 PASS, 0 FAIL, 0 UNJUDGED.
  - The new checks were seen failing with faults put back (run 20261227-073915-12ee). Ready for review.
- 2026-12-27T07:48Z checked: Control-Command-Q locks the screen with each keyboard layout the system offers, tried with Russian and Greek among them
- 2026-12-27T07:48Z checked: A check on a layout without Latin letters, seen failing first
- 2026-12-27T07:49Z Read and accepted by the coordinator. One small change asked (the modifiers are looked at before the letter); it goes into the fortieth version, after main's thirty-ninth is merged into it.
- 2026-12-27T07:49Z Accepted by kit-coordinator. At their word, the key's letter is now looked for only with Control and Command held (no job for this alone). Waiting to merge main after the next landing, then one more run on both types.
- 2026-12-27T08:15Z The thirty-ninth version of the desktop is on main (ae8d13980). This piece is planned for the fortieth.
- 2026-12-27T08:25Z Merged main (the thirty-ninth). Head 0fe86a9a5. On 84d6e5ceb, arm64 (gh-52080245019) and x86_64 (gh-52080250810): unit tests 482 passed, clippy clean, keyboard_lock_key, keyboard_layout and the lock_* steps 283 PASS, 0 FAIL, 0 UNJUDGED. After it only the step's measured time.
- 2026-12-27T08:26Z Read whole again after its merge with the thirty-ninth, right, and joined as the second piece of the fortieth. Both jobs' counts are read: 482 unit tests and 283 lines on each processor type, none red.
- 2026-12-27T10:41Z done

## Result

Control-Command-Q locks the screen with every keyboard layout the system offers, checked with Russian, Greek and French. On main in 0f3579fca with the fortieth version, the whole runs green on both processor types and on macOS (kit 52090782158, desktop 52090795296). Not tried on a real keyboard.
