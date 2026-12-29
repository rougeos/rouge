---
id: T2620
title: Menu bar: an app's own menus give way to the declared ones for a moment
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T13:43Z
---

## Goal

In a run on main (52522842980, image 25, arm64) the check `menus.its-own-stay-when-bound-again` was red once. It was green on the same code in the run before.

An app shows its own menus and is bound again under another bus name. Its own menus are to stay until the new ones are read. In that run the program that reads the menus gave the declared ones first, and the app's own right after.

A person would see the menu bar change twice. Whether the program or the check has the race is not known.

Where: `desktop/system/menus`, and the check in `desktop/system/tests/menus.py`.

## Done when

- [ ] It is known whether a person can see it: the declared menus between an app's own, when the app takes another bus name
- [ ] The cause is repaired, with a check that is red without it in every run and not in one of many

## Log

- 2026-12-29T13:41Z started
- 2026-12-29T13:43Z Cause found by reading: the race is in the program. The bus can tell of the app's new name after the compositor's front line. moved() then ends the reading just begun and tells the declared menus at once, and the next binding reads the app's own again. Three checks added and pushed without the repair; a hosted arm64 job shows them and repeats the old check under load (run 52533418676).
