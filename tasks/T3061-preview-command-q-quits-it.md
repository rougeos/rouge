---
id: T3061
title: Preview: Command-Q quits it
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T12:47Z
parent: T103
---

## Goal

On image 40, x86_64, Control-Q does nothing in Preview, with one window or two. Quit Preview in the menu works, and so does Control-W. Seen 2027-01-01 (53139125008).

Read in the code: Preview’s table names Quit with its key, and nothing in Preview runs it. Whether the framework should then quit, as it does for other apps, is to be found out first.

## Done when

- [ ] The cause is named, by comparing with an app where the key works
- [ ] Command-Q quits Preview with one and two windows, by real keys, on both processors, and every other app of ours is checked for the same

## Log

- 2027-01-01T12:47Z started
