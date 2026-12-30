---
id: T2343
title: Apps: a changed Flathub key reaches the accounts that exist already
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T18:12Z
parent: T1600
---

## Goal

A system update can replace or withdraw Flathub's key in accounts that exist already.

Today an account gets Flathub's key once, when it first gets the source. A changed key in a new image reaches new accounts only. FlatPort gets the better way with T1600: at each sign-in the account's key file is compared with the image's and put right.

Two things to weigh first: that way also puts the address right, which would undo a mirror that a person has set by hand, and it writes every existing account's entry anew once. Flathub's present key ends in June 2027, so this has to stand well before.

## Done when

- [x] What happens to a mirror that a person has set is decided and written down
- [x] A test shows a changed key reaching an account that had the old one, with its apps still updating and a switched-off source still off
- [x] The check for keys near their end covers Flathub's, and says when to act

## Log

- 2026-12-28T19:14Z Flatport's keys now reach accounts that exist with a system update (T1600, c679471ad). The same way is there for Flathub's.
- 2026-12-29T10:32Z started
- 2026-12-29T10:36Z Rule proposed and built: only Flathub's key is put right at sign-in, at any address; the entry is never written, so a mirror, a filter and the switch stay, and an account whose key is the image's is left alone.
- 2026-12-29T11:43Z Committed locally, not pushed: a test with throwaway keys shows the new key reaching an account that had the old one, the switch and the address kept, the app updated; red without the change. The key check names the last day for the new key.
- 2026-12-29T11:43Z checked: A test shows a changed key reaching an account that had the old one, with its apps still updating and a switched-off source still off
- 2026-12-29T11:43Z checked: The check for keys near their end covers Flathub's, and says when to act
- 2026-12-29T11:43Z checked: What happens to a mirror that a person has set is decided and written down
- 2026-12-29T11:44Z Read, and right. A mirror stays: a system update changes only Flathub's key in an account, never its address, filter or switch (D459). It goes with image 27.
- 2026-12-29T13:25Z In the twenty-seventh joint branch, whose build runs now. Nothing is left to write; it is checked on that image.
- 2026-12-29T15:05Z Its rows were green in image 27's full run. It closes when image 28, which holds 27, is on main.
- 2026-12-29T15:05Z Correction of the last entry: no test on an image covers Flathub's key yet. What is shown so far: the service's own tests with a changed key, and on image 27 the same path for the second source (F30) and the remotes as such (F7). A row for Flathub's key is being added, and the task closes when it is green on an image.
- 2026-12-29T15:21Z Added an image row to F30 for Flathub's key in an account that exists (base/flathub-row); trying it on hosted runners.
- 2026-12-29T15:45Z Hosted trial: F30 holds 16 of 16 on an image; with the step at sign-in taken out, the two rows for Flathub's key fail.
- 2026-12-29T15:45Z The missing test exists and is green on an image: Flathub's key is replaced, and later withdrawn, in an account that had the old one, while the person's mirror, filter and switched-off source stay, and Flathub's servers are not asked. With the step at sign-in taken out it fails.
  - The change itself is in image 28, the test in image 29. The task closes when 28 is on main.
- 2026-12-29T17:25Z Image 28's second full run is in its tests, none red at 17:25Z; the task goes on when that image is on main.
- 2026-12-29T18:12Z On main with images 27 and 28 (5388602ded), after a green full run on both architectures.
- 2026-12-29T18:12Z done
