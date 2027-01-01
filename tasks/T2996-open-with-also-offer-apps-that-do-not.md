---
id: T2996
title: Open With: also offer apps that do not list the kind of file
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T04:31Z
parent: T625
---

## Goal

The Open With dialog can also offer apps that do not say that they open this kind of file, under Other Apps, as in the design that the owner looked at (T644).

Today's calls name only the apps that list the kind, and open a file in no other. So the first version of the dialog in Files (T2994) shows the suggested apps alone.

- The call that lists apps also gives the others, apart.
- A file opens in one of them when the person chose it there, and only then. What decides that an app is given a file stays in one place.
- Whether such an app may be kept as the default for the kind is decided in the design of this task.

## Done when

- [ ] The dialog shows Other Apps as in T644's design, for a file and for several of a kind
- [ ] A chosen other app gets the file, and an app that was not chosen never does, each tried on both processors
