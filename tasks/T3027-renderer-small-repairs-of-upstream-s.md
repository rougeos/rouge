---
id: T3027
title: Renderer: small repairs of upstream's, taken before the move
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T13:10Z
parent: T385
---

## Goal

A few small repairs that the renderer's upstream has made are taken onto the version we ship, each alone, before the move to its newest version (T385). Between moves this is the rule (D215; the owner, 24 December).

Only those that touch code we run are taken. Nothing else of upstream's comes with them.

## Done when

- [x] It is known which of them touch code that we run, each with the way it is reached
- [x] Those are on our fork, each with its note in kit/patches/rune, and the pin names them
- [x] Our whole kit and desktop runs are green with them on both processors

## Log

- 2027-01-01T10:25Z Upstream's small repairs are being judged: which of them we run. (t3027-picks)
- 2027-01-01T10:25Z started
- 2027-01-01T10:31Z The repairs to take are picked in a local clone. Now compiling our own crates with them and running our checks. (t3027-picks)
- 2027-01-01T11:37Z Upstream's small repairs that touch code we run are prepared as commits in a local clone, for the coordinator to read; the fork and the pin are unchanged. Our crates compile with them and the checks run showed nothing new; the notes are on kit/upstream-picks, not pushed. (t3027-picks)
- 2027-01-01T11:41Z assigned: kit-coordinator
- 2027-01-01T11:41Z checked: It is known which of them touch code that we run, each with the way it is reached
- 2027-01-01T11:41Z Judged and read by the coordinator. Four of upstream's repairs are taken onto our fork (a9c91521b5, tag pin-2027-01-01a), and desktop 91 has the pin.
  - Ordinary fonts, color glyphs and icons are drawn as before, measured over all 183 font files of the trial, and cost no more.
  - Three further changes of upstream's that were tried are no repairs of this kind. They wait for the move (T385), and so do two that touch nothing we run.
  - A whole kit run on both processors is going now, on kit/upstream-picks.
- 2027-01-01T13:02Z The new renderer version's own whole run is read: 42 jobs green on arm64, x86_64 and macOS (53133399924), only known lines. It lands with desktop 91
- 2027-01-01T13:10Z checked: Those are on our fork, each with its note in kit/patches/rune, and the pin names them
- 2027-01-01T13:10Z checked: Our whole kit and desktop runs are green with them on both processors
- 2027-01-01T13:10Z done

## Result

Four small repairs of upstream’s are in our renderer. Its own whole run was green in 42 jobs on both processors and macOS (53133399924). On main with desktop 91 (761176395b).
