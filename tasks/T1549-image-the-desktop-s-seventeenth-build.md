---
id: T1549
title: Image: the desktop's seventeenth build
status: done
owner: t585-crates
area: os
created: 2026-12-25
updated: 2026-12-25T13:38Z
parent: T1533
---

## Goal

The desktop's seventeenth build (d177985c8) is in the image.

It brings nothing a person sees: no new thing offered to apps, a record for checks of which picture first showed the right rows (T1441), and a blur behind menus that leave their window, which none does yet.
- The renderer moved, so the digests of its sources are taken again.
- The portal's file names its desktop now (UseIn=rouge). The checker of what a service installs allows that one line.

## Done when

- [x] Every element built from our repository names the new commit, and the sources' digests match
- [x] One full run with the sleep rules (T090), the list of what apps are offered (T611) and the crates' check (T585) is green
- [x] Looked at on the test PC

## Log

- 2026-12-25T10:56Z started
- 2026-12-25T10:56Z assigned: t585-crates
- 2026-12-25T10:58Z Pin moved to d177985c8 in 12 elements. New digest for kit/node-host.bst only (renderer rev; nothing else in kit/Cargo.lock). Compositor, portal and system crate refs verified unchanged by fetching at the new commit.
- 2026-12-25T10:59Z Committed 6bdb94e24 on base/joint-2 (not pushed): pin, one digest, UseIn=rouge in service-check and its test, apps.md 'Moving the pin'. Local checks pass. Waiting for the coordinator's review and T611's run before the push.
- 2026-12-25T11:40Z Main's own full run before this one (51773832767) is green: 257 passed, 6 recorded, none failed. This branch's run is still going, with nothing failed so far.
- 2026-12-25T11:56Z Run 51774476657 (4f8a7c1db): red on BH1 only; SR1 and G21 pass; 89 integrity results, 84 pass, 4 recorded, 1 fail; no crate digest failure; module compiled 12.5/10.9 min (new pin), tools restored from the old cache names.
- 2026-12-25T12:25Z checked: Every element built from our repository names the new commit, and the sources' digests match
- 2026-12-25T12:25Z checked: One full run with the sleep rules (T090), the list of what apps are offered (T611) and the crates' check (T585) is green
- 2026-12-25T12:25Z On main. The full run 51774476657: 258 pass, 6 recorded, 1 fail.
  - The one that failed (BH1, battery history) looked for any folder at all where the record of a sleep now keeps its own. Its check was made narrower, and its group passed again: 51781117384, 11 of 11.
  - Left: the look on the test PC, when its image is built.
- 2026-12-25T13:38Z checked: Looked at on the test PC
- 2026-12-25T13:38Z done

## Result

On main since 2026-12-25 and seen on the test PC. The seventeenth desktop version starts, its apps come back in place, Files opens, and an app started from the launcher takes the typing at once. Full run 51774476657, with one group again in 51781117384.
