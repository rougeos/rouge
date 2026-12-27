---
id: T859
title: Before the session ends: the list of work under way
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-24T06:30Z
---

## Goal

Before a sign-out, a restart or a shutdown, the desktop can ask "a transfer is running: finish first or stop?"

It comes from the owner's answer to T799: Files keeps running for a transfer after its last window closes, and a quit offers to finish first or to stop safely.

The login service already keeps a list of work under way that every app can write in and that ends with the app. Tried on our image on 2026-12-23: an ordinary program of the person's adds a line ("Copying 214 photos"), the desktop can read it with the program's number, and the person can still power off. So the base needs no service of its own.

Who does what:
- An app takes a line of the kind `shutdown`, mode `block-weak`, when work begins, and lets it go at the end.
- The desktop reads the list before it ends the session, finds each app from its program number and not from the name it gives, and shows one dialog (Kit).
- The end itself is as today.

## Done when

- [ ] In the image, a line taken by an app of the image is read by the desktop with the right app, and is gone when the app ends or crashes
- [ ] Sign-out, restart and shutdown go on whatever is in the list, once the person has chosen
- [ ] What a sandboxed app may add is ruled on: today it reaches the list only through the desktop portal's request
- [x] The way is written in spec 34 and in the guide for apps

## Log

- 2026-12-23T14:49Z checked: The way is written in spec 34 and in the guide for apps
- 2026-12-23T14:49Z OS coordinator: the way is written in spec 34 (section 5) and in the guide for apps.
  - The image test of the first item goes with the next group of image tests.
  - What a sandboxed app may ask is the owner's, once the portal's backend exists (T341).
- 2026-12-23T14:58Z OS coordinator: the framework's half is read and agreed (T858).
  - Tried from an app's own unit on the lab machine: the line is taken with no password and is gone when the unit stops.
  - A line of another account, or a full block, can still hold a restart. So the desktop gets one call of the base's own: T878.
  - The text is readable by every program. The guide now says: no names in it.
- 2026-12-24T06:30Z From Apps' trial (T1280, T1282): a piece of work that starts just after another ended can be missing from the list for up to 0.9 s, because the framework limits how often it writes.
  - What that means at a sign-out: no question is asked, and the app gets the ordinary end, with 5 seconds to stop safely (spec 34). So a copy may be stopped without a question; it is not cut in the middle of a write by the base.
  - Asked of Kit: the limit is for a change of the text; the first line after an empty list goes at once. The image's test of this list then has that case.
