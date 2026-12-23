---
id: T591
title: Image test: a sandboxed app's launch to a kit app is refused
status: queued
owner: os coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T00:41Z
---

## Goal

Asked by the kit coordinator, 2026-12-23, and agreed by the OS coordinator as a task of its area.

An app built on the framework refuses a launch that a sandboxed app sends to its bus name. Whether the caller is sandboxed is read from the caller's process: its mount namespace and root, then /.flatpak-info under its root. Neither kit's build machine nor a hosted runner can make a caller with a mount namespace of its own, so this case is judged nowhere but on the image, where it is the real one.

The smallest example, in one session of the image's test:

- A sandboxed app (the tests' own Flatpak app, granted a session-bus talk to com.rougeos.Files for this test only) calls org.freedesktop.Application.Activate on com.rougeos.Files, at the object path /com/rougeos/Files, with an empty platform-data dictionary.
- It is answered with the D-Bus error com.rougeos.Launch.Sandboxed, whose message is: a sandboxed app cannot launch another app this way; it opens files through the portal.
- No window of Files opens for it, and nothing of the call reaches the app's code.
- The same call from the session itself is taken: an empty reply, and Files' window opens.

The refusal must hold in both states of Files: running, and not running. Not running is the case that matters most: the bus starts Files' unit for the sandboxed caller, the start serves the name with none of the app's code, refuses the call, and then (Files being kept) goes on with no window at the end of its quiet time, or ends if the app is not kept.

It rides with the image pin that holds the first step of T584.

## Done when

- [ ] The image's test asserts the sandboxed caller's Activate refused with com.rougeos.Launch.Sandboxed and no window opened, with Files running
- [ ] The same with Files not running: its unit is started by the bus, the call is refused, no window opens
- [ ] The session's own Activate is taken in the same session
- [ ] The kit coordinator is told the run and its lines, so that T584 can close
