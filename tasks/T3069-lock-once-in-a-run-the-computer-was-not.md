---
id: T3069
title: Lock: once in a run the computer was not told that it may sleep
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T15:22Z
parent: T2220
---

## Goal

As the computer goes to sleep, the locked screen is shown first, and then the desktop tells it that it may sleep. In one run of desktop 92 that word did not come within 2.5 seconds; it comes after 0.3 as a rule, and after 2 at the latest.

For a person: the computer would sleep up to five seconds late, once in a while. The screen is locked all the same.

Seen once (the desktop run 53150948537, x86_64, first attempt). Desktop 92 changed nothing on this way, so it is older.

## Done when

- [ ] Why the lock screen once did not let the sleep go is known, with a run that shows it
- [ ] Repaired where it is wrong (the desktop or the check), red before and green after on both processors

## Log

- 2027-01-01T15:07Z started
- 2027-01-01T15:07Z 26 of 26 rounds right at once, alone and four at a time; 520 more are going, with the desktop's own log of any round that fails (gh-53156211987, gh-53156216950)
- 2027-01-01T15:22Z 520 of 520 rounds right, each after 0.30 s, on both processors, alone and four at a time (gh-53156211987, gh-53156216950). By reading, the desktop lets the sleep go after 2 s whatever else happens, so that once it most likely did not hear of the sleep, or the check's stand-in for the login service lost the word. Which one is not known
  - It is not tried further by chance. From desktop 93 on the check keeps the desktop's log of such a round, and the next one tells. Waits for that
