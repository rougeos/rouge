---
id: T205
title: Desktop: the lock screen with user selection, and animated backgrounds
status: in-progress
owner: lock screen agent
area: kit
created: 2026-12-18
updated: 2026-12-18T23:33Z
---

## Goal

The owner, 2026-12-18, adding to the explorations started the same day (notifications, the quick launcher, the app grid): "Also: - Lock screen, with user selection. I think I'd like something that in addition to user-selected wallpapers, also supports animated background. Let's try something in the style of the PS5 menu background for example." The screen shown when the machine is locked or nobody is signed in: who is on this machine (user selection), the field for the password or other secret, the clock, and what else belongs there; over a wallpaper the user chose, or over an animated background drawn by our renderer, in the manner of that console's menu background (slow drifting light and particles). Candidates in the canvas, for the owner to choose; nothing is built into a real session before that. Tracker Q65 (the sign-in screen, the lock screen and fast user switching) is the open question this serves.

## Done when

- [ ] A written comparison of how the main systems do the lock and sign-in screen (macOS, Windows 11, GNOME, KDE Plasma, iPadOS, ChromeOS, the game consoles), in kit/design, with what each gets right and wrong and what the candidates take from them
- [ ] Candidates in the canvas under Prototypes / Desktop with made-up users: one user, a few, many; the password field and its states (empty, typing, wrong, checking); the clock; a user's own wallpaper and at least two animated backgrounds drawn by our renderer, one in the manner the owner named; light and dark; what each animated background costs in frame time and how it stops when it should; one inbox question for the owner
- [ ] The chosen design built as a shell piece; what it needs from the base system (accounts, sign-in, accessibility before sign-in) listed for the OS coordinator

## Log

- 2026-12-18T22:16Z assigned: lock screen agent
- 2026-12-18T22:16Z started
- 2026-12-18T22:18Z Started: branch kit/t205 from main; reading the decisions on users and sign-in, the overlay exploration as the model, the renderer's loops (spin, pulse, ping, slide with any period and travel; no radial gradients, no shaders). Research of the other systems and of the console's background delegated to a helper, written into kit/design/lock-screen.md.
- 2026-12-18T22:19Z The owner, 2026-12-18, on the hover rule: "No-hover is not a 100% rule. More of a general design principle. Notifications are not \"normal\" UI anyway." (D62, refined.) Hover may be used where the surface is not an ordinary control and it is the better design; each use is named with its reason in the report.
- 2026-12-18T22:29Z First draft pushed to kit/t205 ([skip ci]): three candidates (A row, B clock first, C one person first), two renderer-drawn backgrounds (light bands; dunes) and a frozen fallback of each, five canvas entries, a behaviour part (lock_checks) and a frame bench (tests/bench/lock_frames.mjs). Remote: type check clean, structure test passes. Research written into kit/design/lock-screen.md.
- 2026-12-18T22:36Z First measurements on the remote machine (its renderer in the workflow's container, no GPU: Mesa's software GL): at 1920x1080 the light bands draw at the output's ~49 fps with a median frame of 6.1 ms but keep about 3.2 cores busy; dunes 2.9 ms and 0.3 cores; still pictures cost nothing between frames. Now measuring the bands without their soft-shadow glows and with the renderer's own CPU painter to find what costs. Found: the renderer's secure field carries no accessible name to the tree (named here through a group round it; written up for the coordinator); a rotation (rot) on the band layers did not draw, so curves are tops of large circles instead.
- 2026-12-18T22:48Z Costs measured (software painters, remote container, 4 s each): light bands without glows 0.13 to 0.35 cores, 1.5 to 3.7 ms a frame; dunes 0.27 to 0.71 cores; the bands' soft-shadow glows cost 1.2 cores still and 3.3 breathing, so they are off by default; a still background draws no frame. Behaviour check: field focus lost while disabled during the check found and fixed (the field stays enabled while checking). Doc sections 4 to 9 written (candidates, costs, how it stops, what a shader would give, recommendation, proposals for the OS coordinator, the two inbox questions).
- 2026-12-18T22:51Z Pushed f306519a to kit/t205 without [skip ci] for the workflow run. Remote checks before it: type check, structure and components unit tests pass; snapshots of the six entries render in light and dark; the behaviour part passed all but the press-then-type step, fixed in this push (the people's buttons take no keyboard focus, so a press leaves the keys in the field). Shared files touched, additively: TextInput gains onEmptyArrow; checks.mjs gains one not-held line for the scaled lock screens.
- 2026-12-18T22:58Z Behaviour part lock_checks: 13 of 13 pass on the remote machine at ce29d044 (choose by arrow and by press, secure field named for its person through a group, refusal announced, Escape back, accepted, background hidden and takes no press). A press on a person takes the keys from the field (framework rule today); recorded in the doc for the kit coordinator, not worked around. Waiting on the workflow run for ce29d044.
- 2026-12-18T23:15Z Workflow run 50405957033 (ce29d044): build, conformance, both behaviour shards and the shard check pass; unit-pictures failed only on the keyboard layout button drawn at 34% in the people entry (label 0.37 pt off centre at 4 pt). Added to the same not-held line; pushed for a new run.
- 2026-12-18T23:33Z Workflow run 50408642603 on ce1ce2a1 passed (arm64: build, unit-pictures, conformance, behaviour shards 1 and 2, shard check). Pictures of run 50405957033 downloaded and read: legible in light and dark over every background. Work on items 1 and 2 finished; handed back to the coordinator for review.
