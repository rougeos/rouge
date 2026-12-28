---
id: T2355
title: Dev environments: our service answers the name that apps ask for host commands
status: in-progress
owner: t826-dev-env
area: os
created: 2026-12-28
updated: 2026-12-28T12:50Z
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
