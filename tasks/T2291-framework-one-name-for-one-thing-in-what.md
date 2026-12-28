---
id: T2291
title: Framework: one name for one thing in what an app writes, before the first release
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T03:09Z
---

## Goal

An app's author meets a few things under two names today. Each rename costs every branch of an app, so it is done once, in one landing, before the first release and after the renderer's move in January.

What the review of 2026-12-28 found still open (T2268, from the proposals of T123):

- A double press has two names, and two old aliases are still read for accessibility and for submitting a field.
- Hovering has two handlers that nothing uses.
- The part of a list in view is said with two names; the height of a row too.
- The type of a key's event is exported twice.
- A list's rows say `title` where other items say `label`.
- Counters for diagnosis stand in the main export.
- Some of the library's own components write short names of the wire in `style`.
- The Rust interface still has two properties under names that TypeScript does not have.
- What `inspect` prints is described nowhere, and one word in it differs from the interface's.

Whether menus, popovers and dialogs say to an app that they opened and closed is asked in the same task: the app's authors say if they need it.

## Done when

- [ ] Each name of the list has one spelling in what an app writes, in Rust and in TypeScript; the old one is gone or is refused with a sentence that names the new one
- [ ] The interface files are written anew, every app under apps/ and kit/apps/ follows, and the change's note for apps lists old and new
