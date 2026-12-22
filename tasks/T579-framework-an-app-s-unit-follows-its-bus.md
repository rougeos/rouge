---
id: T579
title: Framework: an app's unit follows its bus name, and closing hands over with no gap
status: in-progress
owner: app launch agent
area: kit
created: 2026-12-22
updated: 2026-12-22T21:56Z
---

## Goal

An app that closes lets its bus name go first and exits up to 200 ms later. With the unit as generated today, a launch in that gap hangs, and the app cannot be opened through the bus for two minutes.

Found by the OS coordinator on the lab machine with a stand-in program, 2026-12-22; with two lines in the unit (Type=dbus and BusName=) there was no gap: the next launch was answered by a new process in 80 ms, 20 of 20.

The generator writes those two lines for every app that takes its name, and the closing is made right under them: the service manager's stop, which now follows the release at once, is taken as the closing already under way and not as a second one that cuts it short.

## Done when

- [ ] The generated unit of an app that takes its name holds Type=dbus and BusName=, with the generator's test
- [ ] A stop signal that arrives right after the name is released lets the closing's handlers run to their end: state saved, exit status 0, checked in the lifetime part with the signal sent by the check
- [ ] A launch already routed to a process that has released its name is answered with the retryable error and never success; our launcher sends it again and it is delivered once
- [ ] The handoff under the real unit is shown on an image by the OS side (a line for its task)

## Log

- 2026-12-22T21:56Z Created from the OS coordinator's two trials on the lab machine and the app launch agent's reading that the closing on main has the same gap. Design, the coordinator's: the unit gets Type=dbus and BusName=; ending is one path for the closing and for the quiet door of T558: the name is let go first and never taken back, what was already routed is answered (a launch that would be taken gets the retryable error, never success), the handlers run to their end, exit 0; the manager's stop that follows the release is that same ending. Our launcher sends once more. Its own branch from main, landing before T558.
