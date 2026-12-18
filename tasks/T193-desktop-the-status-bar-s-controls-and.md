---
id: T193
title: Desktop: the status bar's controls and the panels they open
status: in-progress
owner: status items agent
area: kit
created: 2026-12-18
updated: 2026-12-18T12:14Z
---

## Goal

The owner, 2026-12-18: "To add to what we'll need: - UI for all the status bar controls. - UI for overlays (audio change, brightness change, etc)." This task is the first item: what each status item at the menu bar's end opens. To design and build once the menu bar itself (D80, T079) is real: the list of status items (network, sound, battery and power, Bluetooth, the clock and calendar, displays and brightness, the keyboard's input source, focus or do not disturb, the camera and microphone indicators of T110, the running-in-the-background indicators of T108, the account's menu), and for each its icon states and the panel it opens. The shell runs no app code and takes what apps contribute as data (spec 15).

## Done when

- [ ] An inventory of the status items with, for each, what macOS shows and what we show, put to the owner to choose from, as the controls inventory was
- [ ] The panels the owner chose, built from kit's components on the menu material, shown in a canvas prototype of the menu bar with made-up state; keyboard reachable
- [ ] What each panel needs from the base system (the services it reads and commands) listed for the OS coordinator

## Log

- 2026-12-18T11:11Z assigned: kit coordinator
- 2026-12-18T12:13Z assigned: status items agent
- 2026-12-18T12:13Z started
- 2026-12-18T12:14Z Given to an agent, first item only: the inventory of status items in kit/design/status-items.md, a recommendation, and a proposed question for the owner's inbox. Branch kit/t193.
