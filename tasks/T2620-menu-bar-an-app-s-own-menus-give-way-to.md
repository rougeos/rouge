---
id: T2620
title: Menu bar: an app's own menus give way to the declared ones for a moment
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T15:24Z
---

## Goal

In a run on main (52522842980, image 25, arm64) the check `menus.its-own-stay-when-bound-again` was red once. It was green on the same code in the run before.

An app shows its own menus and is bound again under another bus name. Its own menus are to stay until the new ones are read. In that run the program that reads the menus gave the declared ones first, and the app's own right after.

A person would see the menu bar change twice. Whether the program or the check has the race is not known.

Where: `desktop/system/menus`, and the check in `desktop/system/tests/menus.py`.

## Done when

- [x] It is known whether a person can see it: the declared menus between an app's own, when the app takes another bus name
- [x] The cause is repaired, with a check that is red without it in every run and not in one of many

## Log

- 2026-12-29T13:41Z started
- 2026-12-29T13:43Z Cause found by reading: the race is in the program. The bus can tell of the app's new name after the compositor's front line. moved() then ends the reading just begun and tells the declared menus at once, and the next binding reads the app's own again. Three checks added and pushed without the repair; a hosted arm64 job shows them and repeats the old check under load (run 52533418676).
- 2026-12-29T14:28Z Seen red without the repair on a hosted arm64 runner (run 52533418676): the three new checks failed in all 35 runs, 30 of them under load; the old check failed in 8 of the 30 loaded runs and 2 of the 5 quiet ones.
  - The repair is pushed: the declared menus wait for the reading under the new name or path. The second red run on main (52525813959, x86_64) has the same values. Both architectures are running now.
- 2026-12-29T15:09Z Repair checked on hosted runners, arm64 (52541530363) and x86_64 (52541548689). On each: the crates' Rust tests pass, menus.py passes 3 of 3 quiet runs (138 lines, no FAIL), and 30 of 30 runs under load have no FAIL line.
  - Branch kit/t2620-menus-again at 2d58bddae7, ready for review and for a workflow run to land on.
- 2026-12-29T15:10Z Repaired, read by the coordinator and in the 73rd build.
  - Without the repair the three new checks fail in all 35 runs. With it, 66 runs on both processors have no failure, 60 of them under load.
  - A person could see it: the menus of the app's package showed for a moment in place of its own when the app took another name.
  - Seen once under heavy load and not looked into: the check menus.anothers-registrar. It gets a task if it comes again.
- 2026-12-29T15:10Z assigned: kit-coordinator
- 2026-12-29T15:23Z checked: It is known whether a person can see it: the declared menus between an app's own, when the app takes another bus name
- 2026-12-29T15:23Z checked: It is known whether a person can see it: the declared menus between an app's own, when the app takes another bus name
- 2026-12-29T15:23Z done
- 2026-12-29T15:24Z checked: It is known whether a person can see it: the declared menus between an app's own, when the app takes another bus name
- 2026-12-29T15:24Z checked: The cause is repaired, with a check that is red without it in every run and not in one of many

## Result

On main with the 73rd build (038043d043). The app's own menus stay in place when the app takes another name; three new checks bring the old fault about each time without the repair.
