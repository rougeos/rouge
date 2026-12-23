---
id: T111
title: An app's "in use" error: the shell draws the message and names the holder (D88)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-23T19:36Z
---

## Goal

D88 (owner, 2026-12-17): "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app. These messages are useless to users and frustrating."

The principle, and how the system finds who holds a thing, are the OS coordinator's (T113). An app is never told who the holder is (D173): the system names it, in its own errors and dialogs.

So what is left here is one small piece, as proposed in specs/32-guarantees-base-system.md, section 1.2:
- the framework's error dialog does not draw such a message itself. It hands the target, as the app sees it (a path, a port), to our portal backend;
- the backend finds the holder, and the shell draws the message with its name, or with the plain words for a part of the system;
- the app learns only that the message was shown and what the user chose (try again, cancel).

It waits for T113: finding the holder was built there as a service, which is parked and comes back as a library.

## Done when

- [ ] How the holder is found is there to build on (T113).
- [ ] The framework's error dialog hands a file, a port or a device that is in use to the portal backend, and the shell's message names the holder; a check holds a case of each, and that the app is not told the name.
- [ ] The desktop's own messages (file manager, eject, settings) never say that something is in use without the name; a check reads every such message.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:25Z The owner, 2026-12-17: "For D88, I meant this more as an OS principle than a kit principle." The principle and the system's answer to who holds a thing go to the OS coordinator (T113).
  - This task is narrowed to kit's part: the framework's way to ask who holds a file, a port or a device, and its standard error dialog saying it, built on what the base system provides;
  - the first Done-when item (the design put to the owner) moves to T113.
- 2026-12-18T00:26Z The same holds for the other guarantees (D84 to D87): handed to the OS coordinator as T114.
- 2026-12-18T02:43Z From the OS coordinator (D173, 2026-12-18): apps learn no more about who holds a thing than Linux allows today; the system knows and names the holder in its own errors and dialogs.
  - So the framework gets no app-facing call for "who holds this": the message naming the holder is the system's to show.
- 2026-12-23T19:35Z reworded the goal; it was:
  - D88 (owner, 2026-12-17): "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app. These messages are useless to users and frustrating."
  - First a design put to the owner (Q203):
  - the cases (a file or folder that cannot be moved, deleted or ejected; a network port; a device such as the camera, the microphone or a disk; a lock on a document),
  - how the system finds the holder and maps it to an app the user knows (apps run in containers, so a process belongs to an app; the base system's part, agreed with the OS coordinator),
  - what the message offers besides the name (show the app, quit it, try again),
  - what is said when the holder is the system itself or cannot be found,
  - and how an app built with the framework gets the same answer for its own error messages (an interface that returns who holds a thing, so that the framework's dialogs can say it).
  - For when the shell and the file manager are built; the design can come earlier.
- 2026-12-23T19:35Z reworded item 1 of 'Done when'; it was: A design put to the owner (Q203), agreed with the OS coordinator where it touches how the holder of a file, a port or a device is found.
- 2026-12-23T19:35Z reworded item 2 of 'Done when'; it was: The framework has a way to ask who holds a file, a port or a device, and its standard error dialog names the app; a check holds a case of each.
- 2026-12-23T19:35Z reworded the title; it was: Messages about something in use name the app that holds it (D88)
- 2026-12-23T19:36Z reworded the title; it was: "In use" errors of an app: the shell draws the message and names the holder (D88)
