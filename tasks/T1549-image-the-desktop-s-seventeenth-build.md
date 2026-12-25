---
id: T1549
title: Image: the desktop's seventeenth build
status: in-progress
owner: t585-crates
area: os
created: 2026-12-25
updated: 2026-12-25T10:59Z
parent: T1533
---

## Goal

The desktop's seventeenth build (d177985c8) is in the image.

It brings nothing a person sees: no new thing offered to apps, a record for checks of which picture first showed the right rows (T1441), and a blur behind menus that leave their window, which none does yet.
- The renderer moved, so the digests of its sources are taken again.
- The portal's file names its desktop now (UseIn=rouge). The checker of what a service installs allows that one line.

## Done when

- [ ] Every element built from our repository names the new commit, and the sources' digests match
- [ ] One full run with the sleep rules (T090), the list of what apps are offered (T611) and the crates' check (T585) is green
- [ ] Looked at on the test PC

## Log

- 2026-12-25T10:56Z started
- 2026-12-25T10:56Z assigned: t585-crates
- 2026-12-25T10:58Z Pin moved to d177985c8 in 12 elements. New digest for kit/node-host.bst only (renderer rev; nothing else in kit/Cargo.lock). Compositor, portal and system crate refs verified unchanged by fetching at the new commit.
- 2026-12-25T10:59Z Committed 6bdb94e24 on base/joint-2 (not pushed): pin, one digest, UseIn=rouge in service-check and its test, apps.md 'Moving the pin'. Local checks pass. Waiting for the coordinator's review and T611's run before the push.
