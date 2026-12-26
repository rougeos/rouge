---
id: T1538
title: Session bus: a limit on the size of one message
status: done
owner: t402-secrets
area: os
created: 2026-12-25
updated: 2026-12-25T10:55Z
parent: T402
---

## Goal

The session bus refuses a message far larger than any program needs, so that no program behind it has to hold one.

Today one message may be as large as the protocol allows, 128 MiB. The system's bus has 32 MiB. What is large goes by a file descriptor, not in the message.

It protects every program that answers a sandboxed app through the portal, ours and the desktop's.

## Done when

- [x] The largest messages of real use are measured (icons, notifications, clipboard, the portals), and the limit is well over them
- [x] A message over the limit is refused and the programs that answer go on, the portal's front end among them; one just under it passes

## Log

- 2026-12-25T08:53Z started
- 2026-12-25T08:55Z Committed on base/bus-message-size, not pushed: the head goes to the coordinator first. A limit in an included file does nothing (seen on dbus-daemon 1.16.6), so the bus is started with a settings file of ours that includes the stock one. 16 MiB: just under answered, just over refused, against a real front end on a build machine. The test on the image (F24) has not run.
- 2026-12-25T08:57Z reworded the goal; it was:
  - The session bus refuses a message far larger than any program needs, so that no program behind it has to hold one.
  - Today the bus lets one message be a gigabyte (its own default). The system's bus has 32 MB. What is large goes by a file descriptor, not in the message.
  - It protects every program that answers a sandboxed app through the portal, ours and the desktop's.
- 2026-12-25T08:57Z The change is read and accepted (OS coordinator, 2026-12-25; not pushed). The limit is 16 MiB.
  - The bus is started with a file of ours that includes the stock one. Tried on a build machine: the stock file's other limits stay as they were (400 connections of one user, 900 match rules on one connection, the same with both).
  - What a program would notice: one that sends more than 16 MiB in a message loses its connection to the bus. Of what we know only a raw picture larger than about 2048x2048 inside a notification is that large.
  - The accessibility bus has settings of its own and is not changed here. It is looked at when a screen reader is chosen.
  - It lands with T1537 on one full run, after the sixteenth desktop; test F24 runs there for the first time.
- 2026-12-25T08:57Z The coordinator read the commit and accepted it, 16 MiB stays; a comment's slip is mended in a second commit. Not pushed: it lands with T1537 on one full run. The accessibility bus has its own settings and is left as it is, to be looked at when a screen reader is chosen.
- 2026-12-25T09:30Z Its first build stopped on a line of the element that YAML reads as something else than a command (run 51762774400). It is repaired on base/battery-history, where it lands with T1537.
- 2026-12-25T10:20Z The full run of the branch (51764232647) is green but for one test, which is not a fault of the limit: a pretend music player there sends an answer of 56 MB, the bus closes its connection as intended, and the later steps of the test use the same player.
  - The test gets a second player for that step. A cover picture inside a message stays far below the limit.
- 2026-12-25T10:25Z G14 sent an answer over the new limit from its one player, which the bus then disconnected. The test is changed: the large answer stays under the limit, and an answer over it has a player of its own. Its run is started.
- 2026-12-25T10:44Z Measured on the test PC (main's image b270bda2b): 906 messages in about 35 seconds, while a GTK app, Chromium and an app of ours started and the portal's settings were read.
  - The largest was 18 KB, a reply. After it come 1.3 KB signals of the service manager.
  - Not seen there, worked out from their form: a raw 256x256 picture of a status icon is 256 KB, a raw 1024x1024 picture inside a notification 4 MB. The clipboard and files go by file descriptor.
  - So 16 MiB is well over what is used.
- 2026-12-25T10:44Z checked: The largest messages of real use are measured (icons, notifications, clipboard, the portals), and the limit is well over them
- 2026-12-25T10:50Z checked: A message over the limit is refused and the programs that answer go on, the portal's front end among them; one just under it passes
- 2026-12-25T10:55Z The repaired G14 run is green. The landing rests on it and on the run before it.
- 2026-12-25T10:55Z done

## Result

On main since 2026-12-25. A person's session bus refuses a message over 16 MiB and ends its sender's connection. The bus and the programs behind it go on.
- In ordinary use on the test PC the largest message was 18 KB.
- Checked by F24 on the image, and by G14 with a pretend music player.
