---
id: T1538
title: Session bus: a limit on the size of one message
status: in-progress
owner: t402-secrets
area: os
created: 2026-12-25
updated: 2026-12-25T08:55Z
parent: T402
---

## Goal

The session bus refuses a message far larger than any program needs, so that no program behind it has to hold one.

Today the bus lets one message be a gigabyte (its own default). The system's bus has 32 MB. What is large goes by a file descriptor, not in the message.

It protects every program that answers a sandboxed app through the portal, ours and the desktop's.

## Done when

- [ ] The largest messages of real use are measured (icons, notifications, clipboard, the portals), and the limit is well over them
- [ ] A message over the limit is refused and the programs that answer go on, the portal's front end among them; one just under it passes

## Log

- 2026-12-25T08:53Z started
- 2026-12-25T08:55Z Committed on base/bus-message-size, not pushed: the head goes to the coordinator first. A limit in an included file does nothing (seen on dbus-daemon 1.16.6), so the bus is started with a settings file of ours that includes the stock one. 16 MiB: just under answered, just over refused, against a real front end on a build machine. The test on the image (F24) has not run.
