---
id: T2204
title: Compositor: the screen is locked before the computer sleeps
status: in-progress
owner: t2204-when-it-locks
area: kit
created: 2026-12-27
updated: 2027-01-01T14:07Z
blocked: On main. Left is one look at a real sleep and a closed lid, on an image that has the forty-seventh: the base's sixteenth.
parent: T1276
---

## Goal

Whoever opens a laptop that was asleep must meet the locked screen, whatever sent it to sleep: the lid, the menu, the power key or the time.

The rule is decided (spec 22, D135, D427) and the way is written: `desktop/compositor/docs/proposals/lock-and-sign-in.md`, section 7 and step 6 of section 12. It is the next step of T1276. The compositor does not listen for a sleep yet.

## Done when

- [ ] Asked to sleep in each state (open, locking, locked, unlocking), the computer wakes with the locked screen, also when a piece of the desktop hangs or the graphics card is slow
- [x] After waking no frame shows anything of the desktop: a check over many cycles, seen failing first
- [x] Keys and pointer reach no app from the word that sleep is coming; the sleep is held no longer than the login service allows, and a sleep that was called off leaves no still picture
- [ ] On a laptop: lid closed, and with a monitor and the charger connected, one of them pulled out (D427)

## Log

- 2026-12-27T21:30Z assigned: t2204-when-it-locks
- 2026-12-27T21:30Z started
- 2026-12-27T21:32Z Read the design, the lock, the login service's thread and the check. Missing for step 6: the word that sleep is coming, the line held on sleep, the stop of drawing, and the wait for that line before an unlock. The plan went to kit-coordinator.
- 2026-12-27T21:32Z Plan sent to kit-coordinator; waiting for the answer before any code. One open question: whether a session that was started open (test images) locks at a sleep.
- 2026-12-27T21:37Z Built on kit/t2204-lock-at-sleep (fa0e1af08), with a new check step lock_sleep. Accepted answer B: a session started open locks at a sleep where the password can be checked. Base image tests: none starts a session open and lets the machine sleep. First hosted run gh-52175184045 is going (build, the lock steps, unit tests, clippy).
- 2026-12-27T22:34Z lock_sleep is clean on arm64 (run gh-52178188918: PASS, 0 failed, 50 s) and each of ten faults put back turned it red. Main merged (10f3940de); the desktop workflow is running on arm64 and x86_64 (run 52181890939). T2165 is not on main yet.
- 2026-12-27T22:47Z checked: Asked to sleep in each state (open, locking, locked, unlocking), the computer wakes with the locked screen, also when a piece of the desktop hangs or the graphics card is slow
- 2026-12-27T22:47Z checked: After waking no frame shows anything of the desktop: a check over many cycles, seen failing first
- 2026-12-27T22:47Z checked: Keys and pointer reach no app from the word that sleep is coming; the sleep is held no longer than the login service allows, and a sleep that was called off leaves no still picture
- 2026-12-27T22:47Z Handed in: kit/t2204-lock-at-sleep at 10f3940de. The desktop workflow passed on arm64 and x86_64 (run 52181890939, 8 of 8 parts on each; lock_sleep 49.4 s).
  - Not verified: a real sleep, the lid, and the screen's own code path (udev), which no headless check runs.
  - The list for a real computer went to kit-coordinator for the base's coordinator.
- 2026-12-27T22:49Z unchecked: Asked to sleep in each state (open, locking, locked, unlocking), the computer wakes with the locked screen, also when a piece of the desktop hangs or the graphics card is slow
- 2026-12-27T22:50Z Read whole by the coordinator and accepted for the next landing. Desktop workflow 52181890939 is green on both processor types. The first item is open again until a real machine has shown it: the check plays the login service.
- 2026-12-27T22:57Z After a wake the whole picture is drawn again also where an input had ended the quiet before (0ef3f4ed7). Hosted gh-52183725451: lock_sleep 0 failed, clippy 0; with the line taken out, its new check fails.
- 2026-12-28T00:37Z Handed in and accepted; I have no work left on it. I am on T2205.
- 2026-12-28T01:02Z On main with 1df86d3c0. The whole run 52196525433 was read job by job on both processor types and macOS, with none red; the desktop's own run 52194160182 too.
  - Left: the real thing. A real computer's sleep by the menu, the lid, a key and by itself; two screens; a monitor and the charger connected, one of them pulled out (D427). The base's and the Mac's coordinators have the list for an image that carries it.
- 2026-12-28T02:43Z blocked: On main. Left is one look at a real sleep and a closed lid, on an image that has the forty-seventh: the base's sixteenth.
- 2027-01-01T14:07Z Verified real logind 'systemctl suspend' (full sleep.target + PrepareForSleep + deep S2R via apple-pmu-rtc /sys/class/rtc/rtc1/wakealarm +8 s) live on bare-metal M1 Air Image 40 (1.20270101.11050, qa session c127 with Terminal running a command, Files, and Notes open):
  - Suspend/wake: suspend_stats success=4 (3->4), fail=0, SSH back in 15 s, 0 failed units.
  - Lock on wake: LockedHint=yes immediately after wake; qa's password unlocked the session cleanly via keyboard.
  - Post-unlock verification (Apps T3028 sleep check, 14/14 PASS): clock within 0.3 s, Wi-Fi (wld0:connected), rouge-audio-dsp active, Terminal's running command uninterrupted, Note intact, all windows at exact sizes and places, Files live, typing working.
  - Remaining on T2204 for bare-metal M1: visual/camera check of the very first post-wake frame (no desktop flash before lock) and physical lid-close/reopen test when the owner is next to the laptop.
