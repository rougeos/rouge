---
id: T3233
title: Settings: Maintenance, with the system's version and its updates
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T10:32Z
waiting: the owner
parent: T3217
preview: canvas kit/t3233-maintenance: Apps/Settings/Maintenance/Maintenance: try it; Apps/Settings/Maintenance/Maintenance: up to date and looking; Apps/Settings/Maintenance/Maintenance: a newer version; Apps/Settings/Maintenance/Maintenance: downloading and ready; Apps/Settings/Maintenance/Maintenance: how the last try ended; Apps/Settings/Maintenance/Maintenance: going back; Apps/Settings/Maintenance/Maintenance: the newest set aside; Apps/Settings/Maintenance/Maintenance: the updater damaged
---

## Goal

Settings shows the system's version and its updates on Maintenance, as the owner approved the area on 2027-01-02 (T372).

The approved page shows the version, a switch and Go Back. It does not show what happens when there is a newer version: how large it is, the download, the restart, and what went wrong. Those states are drawn first and shown to the owner.

The system's half is T3221. Two answers of the owner are open there: whether updates are fetched by themselves, and who may go back.

## Thread

- 2027-01-02T10:32Z agent, iteration 1: Maintenance is drawn over everything an update can do: looking, a newer version, the download, the restart, what went wrong, and going back. Is the design right?
  - Go Back no longer restarts at once. It waits for your restart, and until then Keep Version 1.4 undoes it, so there is no question before it.
  - Going back, and installing again a version that this computer left, are for administrators only. That is my proposal.
  - There is no switch for downloading updates by itself yet, and the system has no Beta channel yet. I would leave Update Channel out until it does.
  - Not tried in a real window yet: the tooltips and the whole path in Try it.

## Done when

- [ ] The owner has seen every state of an update and says the design is right
- [ ] The page is built on the service of T3221, with tests for each state
- [ ] Tested on both processors, and seen on an installed image

## Log

- 2027-01-02T10:17Z started
- 2027-01-02T10:27Z Maintenance is drawn over every state of an update, as eight entries in "Apps/Settings/Maintenance" (prototype only, branch kit/t3233-maintenance, commit 0787cab0d2).
  - Checked: type check; off-screen pictures in English (light and dark) and pseudo-long; the try-it entry goes from Check Now to a newer version in a film.
  - Not checked: real German (the prototypes' own translations are not loaded by the canvas); tooltips under a pointer; nothing on a real window.
- 2027-01-02T10:32Z preview: canvas kit/t3233-maintenance: Apps/Settings/Maintenance/Maintenance: try it; Apps/Settings/Maintenance/Maintenance: up to date and looking; Apps/Settings/Maintenance/Maintenance: a newer version; Apps/Settings/Maintenance/Maintenance: downloading and ready; Apps/Settings/Maintenance/Maintenance: how the last try ended; Apps/Settings/Maintenance/Maintenance: going back; Apps/Settings/Maintenance/Maintenance: the newest set aside; Apps/Settings/Maintenance/Maintenance: the updater damaged
