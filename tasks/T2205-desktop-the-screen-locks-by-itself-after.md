---
id: T2205
title: Desktop: the screen locks by itself after ten minutes
status: in-progress
owner: t2204-when-it-locks
area: kit
created: 2026-12-27
updated: 2026-12-28T02:56Z
blocked: On main. Left is one look on an image that has the forty-seventh (the base's sixteenth): the dim, the lock and the dark on real screens.
parent: T1276
---

## Goal

The owner answered it on 2026-12-26 (T1276): it locks by itself after 10 minutes without a touch, and dims 15 seconds before. Each person can change the time or turn it off.

The design is section 7 and step 11 of `desktop/compositor/docs/proposals/lock-and-sign-in.md`. It comes after the lock before a sleep.

## Thread

- 2026-12-28T01:14Z agent: For your information, no answer needed: fifteen seconds before the screen locks by itself it fades to half its light, over one second, and any touch brings it back. Everything on it can still be read then.
  - You will see it on the first image that has it. Tell me if you want it darker, or slower.

## Done when

- [ ] Untouched for ten minutes the screen locks and goes dark; it dims 15 seconds before, and any touch in that time brings it back with nothing lost
- [x] An app that keeps the screen on keeps it from locking, and the sleep that the base decides stays as it is
- [x] The time is the person's: ten minutes unless they chose another or none, kept in a file they can read, and followed while the desktop runs
- [x] The first movement or click on a dark screen only lights it and is no input to anything; so is the first key, but at a locked screen, where it goes into the password's field

## Log

- 2026-12-27T21:30Z assigned: t2204-when-it-locks
- 2026-12-27T22:47Z started
- 2026-12-27T22:48Z Plan sent to kit-coordinator; waiting for the answer before any code. The one thing not provable headless: switching a screen off so that it keeps its place on the card.
- 2026-12-27T22:58Z A trial for a real card is on kit/t2205-screen-off (08aa404d6): the control command screen_off_probe sets every screen's CRTC ACTIVE to 0 for 1 to 30 s, then on by itself. Hosted gh-52184156322: build and clippy 0. Not yet run on a card.
- 2026-12-27T23:13Z A pack for the test PC (the probe's compositor, a script that puts it in the test session and back, and two trials) is sent to kit-coordinator and os-coordinator. Not yet run on a card.
- 2026-12-27T23:17Z The base tried switching the screen off by the CRTC's ACTIVE alone on a real card: it works, both ways about 0.1 s, the picture back whole, a movement in the dark harms nothing. Not shown: two screens, DisplayPort, a long dark time.
- 2026-12-28T00:07Z Faults put back on a hosted arm64 job (gh-52189138511, gh-52191344713): 13 in all, each red in the screen's step.
  - No lock at the person's time, keep-awake holding nothing, the dim staying, the first input not only lighting, a locked screen keeping the person's time, no dim drawn, dark screens drawn, "never" not taken, the login service's Lock unheard, a key at a dark lock dropped, not lit at wake, a swallowed scroll going on.
  - Two checks were tightened after the first round: the Lock signal is timed against the person's time, and a window is drawn behind a dark lock.
  - The helper's screen family: 11 cases pass; typecheck passes.
  - Desktop and kit workflows started on 81fbcfcaf, main merged.
- 2026-12-28T00:45Z checked: An app that keeps the screen on keeps it from locking, and the sleep that the base decides stays as it is
- 2026-12-28T00:45Z checked: The time is the person's: ten minutes unless they chose another or none, kept in a file they can read, and followed while the desktop runs
- 2026-12-28T00:45Z Handed in: kit/t2205-lock-by-itself at 81fbcfcaf.
  - Kit workflow 52192592821: every job green on arm64 and x86_64. Desktop workflow 52191343974: 8 of 8 parts on each.
  - Step times (arm64, x86_64): screen_unused, new, 47.1 s and 46.9 s; lock_sleep 49.6 s and 50.0 s; machine_sleeps 32.9 s and 32.5 s.
  - Items 2 and 3 ticked from the headless checks. 1 waits for a real machine. 4 is left open: at a locked screen the key that lights it is typed into the password field, as the coordinator decided.
- 2026-12-28T01:02Z reworded item 4 of 'Done when'; it was: The first key or movement on a dark screen only lights it: it is no input to anything
- 2026-12-28T01:02Z checked: The first movement or click on a dark screen only lights it and is no input to anything; so is the first key, but at a locked screen, where it goes into the password's field
- 2026-12-28T01:02Z On main with 1df86d3c0. The whole run 52196525433 was read job by job on both processor types and macOS, with none red; the desktop's own run 52194160182 too.
  - Item 4 is reworded to what was decided: a person who begins to type their password at a dark locked screen loses no letter.
  - Left: item 1 on a real screen, and the owner's look at the dim. A monitor that leaves the bus while dark is T2261.
- 2026-12-28T01:08Z Dim pictures from our compositor over today's desktop, light and dark, sent to kit-coordinator. The sign-in page says how the screens are lit (1612841c6).
- 2026-12-28T01:14Z Seen in pictures by the coordinator: the desktop of today, light and dark, before the dim, halfway and dimmed. At half its light everything can still be read, and it is plain that the screen is about to go.
- 2026-12-28T02:56Z blocked: On main. Left is one look on an image that has the forty-seventh (the base's sixteenth): the dim, the lock and the dark on real screens.
