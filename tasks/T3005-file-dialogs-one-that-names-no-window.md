---
id: T3005
title: File dialogs: one that names no window opens behind the window in use, without the keyboard
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T07:00Z
---

## Goal

On the test PC with image 37, a program asked for a file dialog and named no window of its own. The dialog opened behind the window in use, without the keyboard, and nothing on the screen said that it was there. With a large window in front it cannot be seen at all.

Seen with a program outside the sandbox that has no window, while Zed was in front. Not tried: an app that is in front itself and leaves the name of its window out, as some do. For that one the person has just asked for the dialog, so it should come in front.

How to see it: call OpenFile of the FileChooser portal with an empty parent window and keep the connection open.

## Done when

- [ ] A dialog asked for by the app in front comes in front with the keyboard, even when the app names no window
- [ ] A dialog asked for by a program that is not in front does not take the keyboard, and the person can see that it waits
- [ ] A check for both
