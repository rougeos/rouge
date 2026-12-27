---
id: T1894
title: Image: the thirty-fifth desktop version
status: done
owner: t1-pin-35
area: os
created: 2026-12-27
updated: 2026-12-27T08:56Z
---

## Goal

The image gets the thirty-fifth desktop version (bdbc2b254), which holds the thirty-fourth.

What a person notices: apps that were open start again after a sign-in, and Command is the key for shortcuts in our own apps.

Our image tests follow: those that press a shortcut, and those that count which apps run after a sign-in.

## Done when

- [x] The image holds the desktop at bdbc2b254, with its license texts and its interfaces checked
- [x] Image tests that press a shortcut in our own apps press the right key, and one test shows Command at work
- [x] One image test signs out with an app open and finds it open again after the sign-in
- [x] The Store's own way of telling whose catalogue it reads runs in F14 with the results Apps expects (T1869)
- [x] A full run is green

## Log

- 2026-12-27T01:32Z started
- 2026-12-27T01:32Z 12 pins moved to bdbc2b254 in os/elements; fetching vendored sources (node-host, compositor, kit system)
- 2026-12-27T01:38Z Looked for shortcuts pressed in our apps: integrity.py (launcher's logo+space is the compositor's; 'a' in X11 apps; typed text), guest scripts, lab/smooth-guest.py (logo+space, Esc), lab/kvm.sh and ssh.sh (releases only). None presses Control in our apps.
- 2026-12-27T01:38Z Added in G7: logo+W closes Files' window; the tests' Flatpak app open at the sign-out is back after the next sign-in, behind Files (T1806). Store's catalogue reading added to F14 (73 to 78 checks); launcher.bst checks 'restores = yes'
- 2026-12-27T01:40Z All local checks passed (lint-job tools, harness tests, source fetch for node-host, compositor, system, portal). Committed locally; waiting for the coordinator to read the diff before the push.
- 2026-12-27T01:43Z Coordinator read the diff; pushed base/desktop-35 (971fc55b7) with [image] [integrity:play] [accounts]
- 2026-12-27T01:43Z Restored test app: the desktop runs its desktop entry's Exec, which carries the mode and --seconds 60 (the client needs a mode), so it starts as the test expects. Run 52039673601 in progress.
- 2026-12-27T03:40Z Run 52039673601, F14: five new checks red (node did not find appsService.ts: the Store step ran before the reader's files were copied into its folder); the other 73 checks and every other test of that job pass. Repaired; replayed locally with the pushed files, red before and green after. base/joint-8 at 1888cef07 merged. Not pushed.
- 2026-12-27T03:43Z Run 52039673601, integrity play red too, two causes of ours: G9's battery line now has warning (the pin's new field); the new G7 step signed in again with a picture's width as the password (my variable clash), so it has not judged anything yet. G8's start-words check is fixed by joint-8. Both repaired and committed with the F14 repair; not pushed, for the ninth joint branch.
- 2026-12-27T03:44Z 981e96b7a read and accepted by the coordinator. The new step at the end of G7 has not judged anything yet, so the play group runs once by itself before the ninth joint branch.
- 2026-12-27T03:44Z Pushed base/desktop-35 with [integrity:play] to judge G7's new step and G9. The play group took 22.4 min as a job in run 52039673601 (the group aims at about 15; splitting it is a separate piece).
- 2026-12-27T04:19Z Run 52052325735 is green: G7-G15, X1-X3 and G17-G22 pass. G7's new end takes 13 s after the second sign-in; no crash of Tasks in serial-G7. The play group takes 19.5 min now as a job (22.4 in run 52039673601); splitting it is a separate piece. Time written in os/docs/ci.md, committed locally, not pushed.
- 2026-12-27T04:20Z The thirty-fifth desktop version passes its desktop tests on an image: Command as the shortcut key, and an app that was open opens again at the next sign-in. It is in the ninth joint branch.
- 2026-12-27T04:22Z The Store's reading in F14 was red in the only run that had it, by our test's fault, and its repair was tried locally only. That part now runs by itself on the image of 52052325735: accounts 52056170030, part FP.
- 2026-12-27T04:44Z F14 is green with the Store's reading: run 52056170030 (part FP, on the image of 52052325735), 78 checks, none failed; the five Store answers read in the raw results and sent to Apps (T1869).
- 2026-12-27T04:44Z checked: The image holds the desktop at bdbc2b254, with its license texts and its interfaces checked
- 2026-12-27T04:44Z checked: Image tests that press a shortcut in our own apps press the right key, and one test shows Command at work
- 2026-12-27T04:44Z checked: One image test signs out with an app open and finds it open again after the sign-in
- 2026-12-27T04:44Z checked: The Store's own way of telling whose catalogue it reads runs in F14 with the results Apps expects (T1869)
- 2026-12-27T05:17Z In the ninth joint branch, pushed; full run 52061671260 is under way.
- 2026-12-27T07:02Z In the tenth joint branch (1b3937a52), whose full run 52072405472 has begun. It lands on main when that run is read and green.
- 2026-12-27T07:02Z blocked: Waits for the full run of the tenth joint branch; the thirty-seventh version (T1966) goes in with it.
- 2026-12-27T08:51Z blocked: Lands on main with the tenth joint branch, whose last five test parts are running (52081250835).
- 2026-12-27T08:56Z checked: A full run is green
- 2026-12-27T08:56Z done

## Result

On main since 2026-12-27 (cea48e6ac). The thirty-seventh version replaced it before it landed; what it asked for is in it. Full run 52073455947, with its one red test repaired and run again (52081250835).
