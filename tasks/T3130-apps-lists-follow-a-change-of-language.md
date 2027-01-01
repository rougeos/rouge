---
id: T3130
title: Apps: lists follow a change of language at once
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T22:03Z
---

## Goal

When the language is changed while an app is open, the window changes and some lists keep the old words: “Untitled” in Notes, the rows of Task Manager, the sidebar of Files and its dialogs.

They are kept between two drawings for speed, and the language is not among the things that make them be made again. Found by Kit, which repaired the same in Open With and the app switcher.

Every place in the apps that keeps translated words this way is looked at, and a check finds the next one.

## Done when

- [ ] Each such list shows the new language after a change, tested
- [ ] A check fails when translated words are kept without the language
- [ ] Seen on an installed image: the language is changed with Notes, Files and Task Manager open
