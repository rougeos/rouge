---
id: T2355
title: Dev environments: our service answers the name that apps ask for host commands
status: in-progress
owner: t2355-host-commands
area: os
created: 2026-12-28
updated: 2026-12-28T14:32Z
parent: T826
---

## Goal

The name that apps use to run commands on the computer belongs to a service of ours, and nothing runs on the computer through it (D457).

## Done when

- [ ] Our service owns the name and answers what starting an app needs
- [ ] Flatpak's own helper for it is not in the image, and every build checks who owns the name
- [ ] Every test with apps stays green

## Log

- 2026-12-28T12:46Z assigned: t826-dev-env
- 2026-12-28T12:46Z started
- 2026-12-28T12:50Z Begun: who asks Flatpak's helper for a session was read (only the start of an app). The half page is unfinished; memory per person is still to be measured.
- 2026-12-28T12:58Z Taken over. Now: what an app sees of the computer's certificates, checked on main's TEST image in a VM, and memory and start time; then the page.
- 2026-12-28T13:09Z assigned: t2355-host-commands
- 2026-12-28T13:23Z Waiting over 20 minutes for the one heavy slot of the Mac to make the test VM's disk; several jobs are queued before it.
- 2026-12-28T14:32Z The page before any code is written and goes to the coordinator. Seen on main's image: apps need the certificate socket Flatpak's helper gives; without it GnuTLS and NSS refuse an added certificate. No code yet.
