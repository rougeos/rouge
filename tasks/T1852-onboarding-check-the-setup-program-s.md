---
id: T1852
title: Onboarding — Check the setup program’s progress folder through Kit
status: in-progress
owner: Setup package agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:51Z
parent: T497
---

## Goal

OS T1757 is giving the program ROUGE_SETUP_PROGRESS so the compositor can keep its window records apart. The program is started by the image’s kit-react. Home is temporary. Confirm that a Kit application can see the right folder and reopen its computer answers when Home is replaced.

Try the normal Kit packaging and worker path privately with a generated nonvisual entry and the small T1845 record. Do not install a program, start a window, create an account or choose an app name or storage format.

## Done when

- [ ] Distinguish the program’s folder from temporary Home, ordinary app data and the compositor’s state folder. Test a missing progress location and a second start with a new Home. Leave the OS completion marker and any unrelated records intact.
- [ ] Report which steps used the real launcher or bundler and which were simulated. Supply a bounded replay, identify any missing platform support and list what still needs to run on the image.

## Log

- 2026-12-26T23:51Z started
