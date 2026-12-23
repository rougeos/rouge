---
id: T576
title: Default apps: the base's part (three readings, the lint, the portal's configuration)
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-23T02:22Z
---

## Goal

The desktop's design for which app opens a kind of file is accepted by the three coordinators (kit T558 part 2, kit/docs/proposals/default-apps.md, 2026-12-22). This is the base's part of it.

Three readings on an image that has the desktop entries' cache (T564), which the design marks untried until they are sent to the desktop coordinator. Then three small pieces, each when the design's step that needs it is built.

## Done when

- [ ] Tried on the image and sent: what GIO answers for a kind with two capable apps and no saved choice, and with the chosen app removed
- [ ] Tried on the image and sent: what a sandboxed app's OpenURI and OpenFile do with no portal backend
- [ ] Tried and sent: that Flatpak exports only files named after the app's id, so an app cannot ship a defaults list
- [ ] The lint refuses executables, shared libraries and desktop entries as kinds an image app opens
- [ ] The portal frontend's configuration names the desktop's chooser, once the chooser's backend exists
- [ ] An image-wide defaults list with its two lint lines, when two apps of the image declare one kind

## Log

- 2026-12-22T21:52Z Coordinator: a fourth reading, asked by the desktop's agent, tried on the lab PC with a stand-in (a program that owns a bus name, releases it and exits 3 s later, behind a unit and a service file shaped as the generator writes them; removed after).
  - As generated today (Type=exec, no BusName=): a call in the gap between the release and the exit starts nothing (the unit is still active), hangs to its timeout, and leaves the bus's activation pending for its full 120 s; every launch in those two minutes hangs and fails, and no process starts until they have passed.
  - With Type=dbus and BusName= in the unit: no gap; the call 0.2 s after the release is answered in 80 ms by a new process (the manager stops the old one when the name goes, and the start is queued behind the stop). 20 of 20 calls answered.
  - Sent to the desktop and apps coordinators with what Type=dbus changes; the generator is theirs
- 2026-12-22T21:55Z Coordinator: a fifth reading for the desktop's revised design (the app never releases its name while alive; it exits holding it): with the stand-in on the lab PC, a program that exits while holding its name, a caller every 0.2 s across the exit. Under Type=dbus with BusName=, every call answered, the first after the exit in 80 ms by a new process. Under Type=exec the same in that one run, though the window between the bus and the manager noticing still exists there. One run each. The desktop coordinator ruled: the generator writes Type=dbus and BusName= for an app that takes its name; the Files unit changes with a later pin
- 2026-12-22T21:56Z Coordinator: the last two readings the desktop coordinator asked for before building, both under Type=dbus with BusName=, with the stand-in on the lab PC: a process that exits without releasing its name is followed with no stall (the first call after it answered in 80 ms by a new process); a call routed to a frozen process and never read gets the bus's 'recipient disconnected without replying' error at the instant the process ends, not after a timeout. Limits: the unread case ended by a kill, and one run of each
- 2026-12-22T22:04Z Coordinator: a reading for the desktop's T579, tried with the stand-in on the lab PC: with another process holding the app's name, a unit of Type=dbus with Restart=on-failure and a start limit of 3 in 60 s. If the unit's process exits 1 on finding its name held, the unit hits its start limit in four seconds, and after the holder has gone launches by the bus fail for at least 110 s. If it exits 0, the unit just ends, nothing is counted, and the first launch after the holder has gone starts it at once. Sent: the app should end with status 0 in that case; no unit line needed
- 2026-12-23T00:22Z Coordinator: the desktop's launch serving is on main as a26397bb (kit T558): a start by the bus carries --from-bus, an app declares what it opens (kit.opens), and a quiet app ends after 60 s unless kept. The pin on base/desktop-next moves to it (agent at work), with a reading of what the flag does to our sign-in start of Files
- 2026-12-23T00:52Z Coordinator: Files declares that it opens folders on main as 0b640296 (apps T557). The next pin moves to it, with a first image check of installed activation in G8: gio's default for inode/directory, a folder opened through gio in the running Files, a folder outside Home refused (agent at work on base/desktop-next)
- 2026-12-23T00:53Z Delegated agent (on base/desktop-next, not pushed): adding to G8 the image's answer for inode/directory (gio mime) and gio open of the home folder and of /usr, against Files' handler at 0b640296 (apps T557)
- 2026-12-23T01:04Z G8's opens written on base/desktop-next (not committed yet):
  - gio mime inode/directory parsed strictly to glib 2.88.3's gio-tool-mime.c format (the image's glib source).
  - gio open /usr first, with no Files window: exit 0 (kit judges the kind only), no window for 10 s, the same process (folderCache.ts:106 declines a path outside $HOME/user).
  - Then, in the second session (Files again windowless at sign-in), gio open of a new $HOME/user/g8-open-<hex>: one window, the same process, and exactly one new row in windows.sqlite whose path is that folder.
  - The child case is in the second session because the compositor's control socket has no way to close the first session's Activate window.
- 2026-12-23T01:04Z Commit e1b7157f on base/desktop-next (signed, not pushed): G8's opens with gio, its criterion, os/docs/ci.md and os/docs/apps.md. Local checks all pass. Not run on an image.
- 2026-12-23T01:05Z Coordinator: read f6f15ff1 and e1b7157f on base/desktop-next (signed, local): the seven elements pinned to 0b640296, Files' element checking its entry's MimeType=inode/directory; and an Exec ending in --files %F, and G8 now opening folders through gio: gio's default for inode/directory read from glib 2.88's own output format; 'gio open /usr' with no window open gives exit 0, no window in readings over 10 s and the same process; in the second session, 'gio open' of a new child folder of Files' Home gives one window from the same process, and Files' own database holds one new row with that folder. Not seen on an image: all of it. Four things the first run settles are named in the agent's report (gio's answer, the caller check accepting gio, Node reading the database beside Files, Files starting in the second session)
- 2026-12-23T02:22Z Coordinator: the first check is on main with the pin's merge and green on run 51215608652 (G8): gio mime names Files for inode/directory; gio open of a folder of the person's Home reaches the running Files, one window, one saved row; a folder outside Home is answered with no window. The typing step of G7 follows autocorrect: 'the wrnog word' reads back 'the wrong word', and 'qzxv' is the one word marked
