---
id: T3077
title: Dock: an app that waits for the person shows it
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T16:33Z
parent: T3005
---

## Goal

A program that is not in front may ask the person something, for example with a file dialog. Its window rightly does not take the keyboard. But it can lie behind a large window, and then nothing on the screen says that it is there. The person waits for the app, and the app waits for the person.

Seen on image 41: a file dialog behind Settings, with only its edge in sight (T3005).

The desktop already knows which app asks for attention. Only the sign is missing. The classic Mac has the app's icon hop in the dock. That is where the design round starts, with a quiet form for reduced motion.

## Done when

- [ ] How an app says that it waits is settled with the owner in a design round
- [ ] An app that asks for attention, or whose dialog waits behind another window, shows it in the dock until the person goes there; with reduced motion nothing moves
- [ ] A screen reader says it once
- [ ] Seen on an installed image with a file dialog behind a large window
