---
id: T1968
title: Software — Stop matching the original install after its copy disappears
status: in-progress
owner: Software installation agent
area: apps
created: 2026-12-27
updated: 2026-12-27T05:45Z
parent: T508
---

## Goal

In T1965 the first local reading could lack the installation identity. After an authoritative reading with no account copy, a later reinstall of the same build could acquire the first job’s source confirmation.

Keep Done. Prevent a comparison made for the old copy from being attributed to the replacement. Distinguish a confirmed absence from a failed or superseded read. Leave service changes and persistence out of this fix.

## Done when

- [ ] Reproduce the wrong verdict in the existing Software tests. Cover both source marks, a first missing or absent copy, a different identity, failed or late readings and an unchanged installation. The original outcome remains and no write repeats.
- [ ] Review the focused change, run the Software checks and hand it to Kit. Verify both Linux targets and match the change on main.

## Log

- 2026-12-27T05:45Z started: Adding the observed gap to the two-window checks and keeping the change local to Software.
