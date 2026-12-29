---
id: T2641
title: Desktop: the prompt that asks whether it is really you
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T19:34Z
parent: T2530
---

## Goal

An app asks the computer to check that it is really you, and the computer's own prompt appears (D475). The person types their account's password there. The app hears only yes or no.

The base's half asks the desktop over the lock's connection, version 2, as the question for an administrator does (T2380). This is the desktop's half: the words, who asks, and the person's own password.

## Done when

- [ ] Each of the four questions (it is you, unlock, a command as administrator, a key of ssh) has its own sentence, with the app's name as sure as the computer is of it; an unknown one has a general sentence
- [ ] The keys go to the prompt at once only where the asking app's window is in front, and after a click otherwise
- [ ] Checked on both processors against the base's example lines, each check seen red with its fault
- [ ] Drawn in light and dark and looked at by the coordinator, and shown to the owner

## Log

- 2026-12-29T18:35Z started
- 2026-12-29T18:35Z Both halves are written on kit/t2641-really-you: the compositor takes the question (keys at once only where the asking app's window is in front), and the lock's program draws it. The program's unit tests and types are green here. The compositor, the step and the real program's part are not yet run.
- 2026-12-29T19:09Z First hosted runs: the compositor builds, 749 unit tests and clippy pass on both processors, lock tests 69 pass. Red were the new step (its window was not of the asking app; a question answered before it was told) and one reader check in the part (the program was told to say 'click' before the question had taken input). All three fixed, runs again.
- 2026-12-29T19:34Z The real program's part is green on both processors: 18 PASS, lock tests 70 (runs gh-52595432598, gh-52595462052). The compositor's steps run again after two checks were set right; planted faults run beside them.
