---
id: T3068
title: Two more ways of giving a document keep to reading only
status: queued
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T14:28Z
parent: T3003
---

## Goal

An app that only shows files gets a document for reading only from Files, the Open dialog and the command gio open (D239, T3003).

Two ways do not look at that yet: a file dragged or pasted into the app, where the sender decides, and an app that is started over the bus. Preview is not affected by the second today.

To be done before a second app takes the mark of an app that only shows files.

## Done when

- [ ] A file dragged or pasted into such an app is given for reading only, shown on an image
- [ ] An app that only shows files and is started over the bus gets reading only, or cannot be packaged that way
