---
id: T3056
title: Lock screen: reduced motion stops its background
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T19:06Z
parent: T2837
---

## Goal

On the M1 Air, with reduced motion on for the account, the background of the locked screen moves as if it were off: 60 pictures a second for the first minute. Measured by the Mac coordinator, 2027-01-01, image 39.

The program that draws the locked screen runs apart from the person's session and asks the system for the setting, where nobody answers it. The compositor knows the setting of the person whose session is locked, and tells this program already whether its screen comes and goes with a move.

The background follows what the compositor says. The sign-in screen has no person yet, and keeps its movement.

## Done when

- [x] With reduced motion on for the person, the locked screen's background stands still, in a check that is red before
- [ ] Turning the setting on or off counts at the next lock, with no restart
- [ ] The sign-in screen's background moves as before
- [ ] Seen on a laptop: next to no pictures drawn while locked with reduced motion

## Log

- 2027-01-01T12:19Z Repaired on kit/t3056-lock-still for desktop 92: the background follows what the compositor says of moves. A new test was red on the old call; all 93 tests of the lock pass.
  - Left: on a laptop, next to nothing drawn while locked with reduced motion on
- 2027-01-01T12:19Z started
- 2027-01-01T12:19Z checked: With reduced motion on for the person, the locked screen's background stands still, in a check that is red before
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760). Left: seen once on image 42
- 2027-01-01T18:01Z Image 42, x86_64 hosted (run 53175569636): cannot be judged in a VM. The lock's background does not move there even without Reduce Motion (12 pictures in the first 8 s identical), and neither does the sign-in screen's. It needs a laptop.
- 2027-01-01T18:10Z A virtual machine cannot show it, as the lock's background never moves there. It is looked at on the M1 Air with image 42, today
- 2027-01-01T19:06Z Image 42 runs on the M1 Air. The Mac coordinator measures this there, right after the apps' own checks
