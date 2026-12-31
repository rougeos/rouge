---
id: T2772
title: Locked screen: the key that wakes the computer is not typed into the password field
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
---

## Goal

The owner, 2026-12-30, using the M1 laptop: "when waking up the macbook, the first key shouldn't be counted. Right now it's typed into the password field."

Until now this was meant so: on a dark locked screen a key lit the screen and was the password's first letter too (T2205). The owner's word changes that.

## Done when

- [ ] A key that wakes the computer from sleep, or lights a dark locked screen, only does that: nothing of it reaches the password field, also while it is held down
- [x] The keys after it are typed, each of them, also when they come before the picture is there
- [ ] After the lid is opened, the first key pressed is typed as ever
- [ ] Seen on the M1 laptop

## Log

- 2026-12-30T09:59Z started
- 2026-12-30T09:59Z Started: worktree on kit/t2772-wake-key from kit/joint-81. Reading the dark-screen input path.
- 2026-12-30T10:04Z Built on kit/t2772-wake-key: the first key on a dark locked screen, and the key that woke the computer (told by the time it was pressed, also when read after the word that the sleep is over), only light the screen. Tests added to screen_unused and dark_wake. Running hosted checks on both processors.
- 2026-12-30T10:28Z Hosted checks on arm64 and x86_64 at 8884bdcadb (gh-52727054851, gh-52727075817): screen_unused, dark_wake, lock_sleep, machine_sleeps and eight neighbouring steps pass, 784 unit tests and clippy pass.
  - With the old rule put back the new checks fail; with only the look at the key's time removed, or only the re-arming after a sleep, the matching race checks fail.
  - No full desktop run: it joins Build 81. Not tried on the laptop.
- 2026-12-30T10:28Z checked: The keys after it are typed, each of them, also when they come before the picture is there
- 2026-12-30T10:29Z Read by the coordinator at 8884bdcadb: right, and in Build 81.
  - On a dark locked screen the first key only lights it. The key that woke the computer is dropped too when it is read late: told by the time it was pressed.
  - Every key after it is typed, also before the picture is there. A press of the pointer or the lid takes no key away.
  - Left for the laptop: whether the key that wakes it comes in time, and whether opening the lid is reported.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
