---
id: T3056
title: Lock screen: reduced motion stops its background
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T19:59Z
parent: T2837
---

## Goal

On the M1 Air, with reduced motion on for the account, the background of the locked screen moves as if it were off: 60 pictures a second for the first minute. Measured by the Mac coordinator, 2027-01-01, image 39.

The program that draws the locked screen runs apart from the person's session and asks the system for the setting, where nobody answers it. The compositor knows the setting of the person whose session is locked, and tells this program already whether its screen comes and goes with a move.

The background follows what the compositor says. The sign-in screen has no person yet, and keeps its movement.

## Done when

- [x] With reduced motion on for the person, the locked screen's background stands still, in a check that is red before
- [x] Turning the setting on or off counts at the next lock, with no restart
- [ ] The sign-in screen's background moves as before
- [x] Seen on a laptop: next to no pictures drawn while locked with reduced motion

## Log

- 2027-01-01T12:19Z Repaired on kit/t3056-lock-still for desktop 92: the background follows what the compositor says of moves. A new test was red on the old call; all 93 tests of the lock pass.
  - Left: on a laptop, next to nothing drawn while locked with reduced motion on
- 2027-01-01T12:19Z started
- 2027-01-01T12:19Z checked: With reduced motion on for the person, the locked screen's background stands still, in a check that is red before
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760). Left: seen once on image 42
- 2027-01-01T18:01Z Image 42, x86_64 hosted (run 53175569636): cannot be judged in a VM. The lock's background does not move there even without Reduce Motion (12 pictures in the first 8 s identical), and neither does the sign-in screen's. It needs a laptop.
- 2027-01-01T18:10Z A virtual machine cannot show it, as the lock's background never moves there. It is looked at on the M1 Air with image 42, today
- 2027-01-01T19:06Z Image 42 runs on the M1 Air. The Mac coordinator measures this there, right after the apps' own checks
- 2027-01-01T19:52Z M1 Air, image 42, same brightness, the whole machine's power over 20 s: the still desktop 4.33 W; locked with reduced motion 4.36 W, and the compositor used no processor time in 10 s; locked with the moving background 6.97 W.
  - So with reduced motion nothing is drawn. The moving background costs 2.6 W for as long as the locked screen is lit. Left: whether the setting counted at the next lock with no restart, and the sign-in screen's background
- 2027-01-01T19:52Z checked: Seen on a laptop: next to no pictures drawn while locked with reduced motion
- 2027-01-01T19:59Z checked: Turning the setting on or off counts at the next lock, with no restart
- 2027-01-01T19:59Z M1 Air, in one session with no restart: with reduced motion no picture in 5 s of the locked screen; switched off, the next lock moves at 60 pictures a second. Left: a look at the sign-in screen's background at the next sign-out
