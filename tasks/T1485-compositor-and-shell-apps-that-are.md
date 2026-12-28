---
id: T1485
title: Compositor and shell: apps that are paused when memory runs out, and the person's choice
status: in-progress
owner: t2411-drag-stop
area: kit
created: 2026-12-24
updated: 2026-12-28T22:51Z
parent: T1308
---

## Goal

When memory runs out, the system pauses the apps and the desktop asks the person what to quit (D173, D197).

The base system's half is a service that pauses, says what is paused and takes two orders: end this one, go on. This task is the desktop's half: the dialog, and a compositor that does not lose a paused app.

Today an app that does not read is disconnected once a small buffer is full, and it exits when it goes on. In the trial that took between 400 and 1500 movements of the pointer over its window.

## Done when

- [x] At once, and useful without the rest: the buffer for each app is larger, so that an app which hangs for a moment is not lost
- [ ] While apps are paused the compositor sends them nothing, waits for none of them, keeps their last picture, and does not call them hung
- [ ] The dialog takes pointer and keyboard in the frame in which the pause is told; it lists apps and environments by name with their memory, another person's as one line, with End and Go On, and never answers for the person
- [ ] After going on every app gets the present state (size, focus, screens) and is still there

## Log

- 2026-12-25T10:25Z From the OS side, tried three times on the test PC with Chromium: an app is ended by stopping its unit or scope through the person's service manager, not with `flatpak kill`. After `flatpak kill` a helper process and its scope stay (about 25 MB, no window, not listed by `flatpak ps`), which would look like an app that still runs. An app can have more than one scope.
- 2026-12-28T21:53Z assigned: t2411-drag-stop
- 2026-12-28T21:53Z Begins with the compositor's half (items 1, 2 and 4): an app that hangs or is paused is not lost, and has the present state when it goes on. The question to the person comes after it, and its look is settled with the owner.
- 2026-12-28T21:56Z started
- 2026-12-28T22:15Z Measured on the 67th's tree (hosted job gh-52395541207, arm64, pixman; the client stopped by SIGSTOP). Each act was first seen to reach a client that reads.
  - Never cut off: 60,000 movements (a minute at 1,000 a second), 20,000 scrolls, 150 times lock and unlock.
  - Cut off by: 960 keys, 730 crossings of the pointer, 660 changes of the keyboard's focus, 430 screens that come and go, 755 changes of scale and back.
  - As it goes on after 120 such acts and 2,000 movements it is sent 1,700 events at once.
  - The first run (gh-52394079286) is void but for the scale: a client that was cut off keeps its window until another client speaks, and the script did not have one speak.
- 2026-12-28T22:15Z The goal's figures (lost after 400 to 1,500 movements) are from before T1486, which is on main since 2026-12-24 and keeps 32 KiB for each app.
  - The base's side is agreed with os-coordinator: the compositor asks the memory guard itself, as the session's leader. The plan is with the kit coordinator.
- 2026-12-28T22:15Z checked: At once, and useful without the rest: the buffer for each app is larger, so that an app which hangs for a moment is not lost
- 2026-12-28T22:15Z The plan for a paused app is agreed with the coordinator: nothing is sent to it by the desktop itself, what it asks for is answered, and as it goes on it gets its present state once.
  - Item 1 is ticked: T1486 did it on 2026-12-24, measured again today.
- 2026-12-28T22:33Z The compositor's half is written on kit/t1485-paused (52fb0c48f6, e211e75786), not yet built green.
  - What a paused app would be sent waits and goes once; the lines for the question's program are agreed with T2487 (desktop/compositor/docs/memory-line.md).
  - Next: the check (step paused) with its faults, and one trial of X11 apps.
- 2026-12-28T22:51Z What an X11 app that reads nothing does, tried once (gh-52401589645, arm64, Xwayland 24.1.15, the image's bridge):
  - With its own server running it is not cut off. After 60,000 movements and 5,000 keys its server had grown by 2 MiB, 32 bytes an event. As it read again it was still connected.
  - Other X11 apps are not held up, as each has a server of its own (D196): neither by a grab of the keyboard nor by one of the server.
  - Two apps on one server, which the image never has: a grab of the keyboard stops the other's keys.
  - Nothing to build for it. An app and its server that both stand still are tried next, with the guard's word and without.
