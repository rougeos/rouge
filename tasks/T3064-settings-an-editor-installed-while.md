---
id: T3064
title: Settings: an editor installed while Settings is open can be linked at once
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T13:31Z
parent: T2726
---

## Goal

With an environment’s page open, VS Code is installed. The page goes on saying “No installed apps ask to run commands in an environment.”, which is not true, also 90 seconds later. The system’s two services list VS Code at once. After Settings is quit and opened again the switch is there. Seen three times with image 40 on x86_64, 2027-01-01.

A person who installs an editor in Software and comes back to Settings is to find it there.

## Done when

- [ ] An app installed or removed while the page is open shows or goes without a restart of Settings, in a test that failed before
- [ ] Seen on an installed image, with an editor installed from Software

## Log

- 2027-01-01T13:31Z started
- 2027-01-01T13:31Z i38-settings: cause, and a correction of my own finding.
  - The page reads the apps when it appears, at a job of the apps service, at a change of the links, and when the window becomes active. Nothing follows a flatpak command.
  - My look on image 40 never left the Settings window, so no reading was due. On image 38 the same case showed the switches on return to the window. 'Only after a restart' was wrong.
  - The fault that is there: each reading again took the Apps section off the page, which closes an open question and loses a press.
  - Repair on kit/settings-new-editor: the page stays while it is read again (test failed before).
