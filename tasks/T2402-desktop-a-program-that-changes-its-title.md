---
id: T2402
title: Desktop: a program that changes its title without end does not keep the desktop busy
status: done
owner: t2413-popup-check
area: kit
created: 2026-12-28
updated: 2026-12-28T19:56Z
parent: T2390
---

## Goal

A program outside a sandbox that changes its window's title all the time has the list of programs told again up to 60 times a second, to every part of the desktop that reads it.

It was so before the dock's windows (T2390), whose own list is told four times a second at most. The same rule fits here.

Costs a person some battery with such a program open; nothing is lost and nothing is shown to anyone else.

## Done when

- [x] What each piece of the desktop is told of the open programs comes at a bounded rate, with a line in the check that counts it
- [x] The window in front still shows a new title at once

## Log

- 2026-12-28T16:52Z assigned: t2413-popup-check
- 2026-12-28T16:53Z started
- 2026-12-28T16:56Z Committed: title changes are told at once and then four a second, the window in front and the others each by their own clock; the feed step's floods now move the keyboard to and fro, since titles alone no longer fill a socket. A new step, title_pace. Not yet built.
- 2026-12-28T16:57Z Head 2bbe9ce55 (both tasks, from main before the 64th) is building in gh-52342079046: clippy both forms, unit tests, the touched steps, five faults put back.
- 2026-12-28T17:24Z Kit coordinator: read and accepted for the 65th build. A changed title is told at once, then four times a second at most, the last one always.
- 2026-12-28T17:39Z checked: What each piece of the desktop is told of the open programs comes at a bounded rate, with a line in the check that counts it
- 2026-12-28T17:39Z checked: The window in front still shows a new title at once
- 2026-12-28T17:39Z Head 5c63872e3 is ready for the 65th (gh-52346327003 green). Not measured: the battery's side; only the lines told are counted.
- 2026-12-28T19:19Z In the 65th's joint tree (kit/joint-65), on main with that build, about 22:30Z. The compositor's run of that tree is green on both processors.
- 2026-12-28T19:56Z done

## Result

On main with the 65th build (3d698d72c). A changed title is told at once, then four times a second at most, the last one always.
