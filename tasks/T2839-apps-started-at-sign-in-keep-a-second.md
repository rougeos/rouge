---
id: T2839
title: Apps started at sign-in keep a second title bar: they wait too short for the desktop
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T03:47Z
---

## Goal

An app asks the desktop, before its first window, whether it draws the shape of a window. It waited 300 ms for the answer.

At sign-in the desktop is busy for longer than that. Files and Tasks, started with the session on desktop 82, gave up after 346 and 398 ms (their own lines in the log). For as long as they ran:

- their windows had the desktop's title bar above their own;
- their menus and their windows' names, which hang on the same answer, are not given to the desktop either.

Files runs from sign-in to sign-out, so it stays that way for a whole session.

## Done when

- [x] An app whose question the desktop answers after 1.5 s opens with its own title bar, with its menus and its windows' names, in a check that is red without the change
- [x] A desktop that never answers still lets the app open, with one line in the log
- [x] On main

## Log

- 2026-12-31T01:05Z started
- 2026-12-31T01:11Z The wait is 5 s (kit/t2839-late-desktop, da94ca05b0), with a check of a desktop that answers after 1.5 s. The first hosted runs judged nothing: they had no compositor. Run again with one, with the new wait and with the old.
- 2026-12-31T01:20Z checked: An app whose question the desktop answers after 1.5 s opens with its own title bar, with its menus and its windows' names, in a check that is red without the change
- 2026-12-31T01:20Z checked: A desktop that never answers still lets the app open, with one line in the log
- 2026-12-31T01:20Z Proven on a hosted runner with our compositor (gh-52876512385): a desktop that answers after 1.5 s gives one title bar with the 5 s wait, and two with the old 300 ms. One that never answers still lets the app open, after 5 s, with one line in the log. In kit/joint-83.
- 2026-12-31T03:47Z checked: On main
- 2026-12-31T03:47Z done

## Result

On main with the 83rd build of the desktop (6d5310e686): an app started at sign-in waits up to 5 s for the desktop's word, so it has one title bar.
