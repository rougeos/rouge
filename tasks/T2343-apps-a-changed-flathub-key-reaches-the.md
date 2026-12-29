---
id: T2343
title: Apps: a changed Flathub key reaches the accounts that exist already
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T13:25Z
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
