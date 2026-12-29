---
id: T2343
title: Apps: a changed Flathub key reaches the accounts that exist already
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T10:36Z
parent: T1600
---

## Goal

A system update can replace or withdraw Flathub's key in accounts that exist already.

Today an account gets Flathub's key once, when it first gets the source. A changed key in a new image reaches new accounts only. FlatPort gets the better way with T1600: at each sign-in the account's key file is compared with the image's and put right.

Two things to weigh first: that way also puts the address right, which would undo a mirror that a person has set by hand, and it writes every existing account's entry anew once. Flathub's present key ends in June 2027, so this has to stand well before.

## Done when

- [ ] What happens to a mirror that a person has set is decided and written down
- [ ] A test shows a changed key reaching an account that had the old one, with its apps still updating and a switched-off source still off
- [ ] The check for keys near their end covers Flathub's, and says when to act

## Log

- 2026-12-28T19:14Z Flatport's keys now reach accounts that exist with a system update (T1600, c679471ad). The same way is there for Flathub's.
- 2026-12-29T10:32Z started
- 2026-12-29T10:36Z Rule proposed and built: only Flathub's key is put right at sign-in, at any address; the entry is never written, so a mirror, a filter and the switch stay, and an account whose key is the image's is left alone.
