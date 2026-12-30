---
id: T2772
title: Locked screen: the key that wakes the computer is not typed into the password field
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T10:04Z
---

## Goal

The owner, 2026-12-30, using the M1 laptop: "when waking up the macbook, the first key shouldn't be counted. Right now it's typed into the password field."

Until now this was meant so: on a dark locked screen a key lit the screen and was the password's first letter too (T2205). The owner's word changes that.

## Done when

- [ ] A key that wakes the computer from sleep, or lights a dark locked screen, only does that: nothing of it reaches the password field, also while it is held down
- [ ] The keys after it are typed, each of them, also when they come before the picture is there
- [ ] After the lid is opened, the first key pressed is typed as ever
- [ ] Seen on the M1 laptop

## Log

- 2026-12-30T09:59Z started
- 2026-12-30T09:59Z Started: worktree on kit/t2772-wake-key from kit/joint-81. Reading the dark-screen input path.
- 2026-12-30T10:04Z Built on kit/t2772-wake-key: the first key on a dark locked screen, and the key that woke the computer (told by the time it was pressed, also when read after the word that the sleep is over), only light the screen. Tests added to screen_unused and dark_wake. Running hosted checks on both processors.
