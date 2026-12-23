---
id: T858
title: Windows: one that stays while work is under way, and a question before the app quits
status: queued
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T14:17Z
---

## Goal

An app with work under way stays visible until the work is done or stopped, and says so before it quits.

The owner on Files' transfers (T799, 2026-12-23): "We will not kill the Files app on last window close, it's a special app. So it keeps on running. But we need the transfers to be visible somehwhere. So I think if the user collapsed the transfer into the standard window, and the last window gets closed, it restored the dedicated, unclosable transfer window."

What the framework owes an app:

- A window that cannot be closed while the app says so. Its close control shows it, and closing from outside (the title bar, the dock, a key) does the same as the control.
- A request to quit that the app hears before anything is torn down. It can finish first, stop safely, or ask the person.
- The same question before the person signs out, restarts or shuts down. The session asks, and names the app and its work. The base ends every app with SIGTERM today and asks nothing; its side is a task of the OS area.

An app can never hold the person: force quitting always works, and signing out can always go on.

It needs no second window at once (T820): the transfer window opens as the last browser window closes, which an app can do today.

## Done when

- [ ] The interface is agreed with the apps coordinator (Files) and the OS coordinator (the session's end) before any code
- [ ] A window that cannot be closed looks and behaves so on Linux and on a Mac; it can again as soon as the app says so
- [ ] The app is asked before it quits, on every way out but a forced one, and an app that does not answer in time is named to the person
- [ ] The checks see each way to close and to quit, and each is seen to fail once
