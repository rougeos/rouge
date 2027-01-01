---
id: T3003
title: Documents opened by other ways than Files keep to reading only too
status: queued
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T06:25Z
---

## Goal

An app that only shows files, as Preview, gets a document for reading only when it is opened from Files or the Open dialog (D239). Flatpak has a way of its own to hand over a document, used for example by the command `gio open`. It does not look at that mark yet, so the app may get writing too.

Find which ways of opening use it on our image, and have them keep to D239.

## Done when

- [ ] Each way a document is opened on the image is listed, with the right the app gets
- [ ] An app that only shows files gets reading only by every one of them, shown on an image
