---
id: T1678
title: Files — Retire saved window state after the restore offer expires
status: in-progress
owner: Files restore review
area: apps
created: 2026-12-26
updated: 2026-12-26T20:07Z
blocked: Safe retirement needs Kit to confirm that a saved placement can no longer be requested, including offers accepted or set aside across sessions. Current restore replies can’t establish this. Files must also recheck pending and open window keys before retirement.
parent: T1490
---

## Goal

A saved window may still be offered after an empty initial restore. Keep those windows eligible without affecting placement of a newly opened window. Retire obsolete window rows separately once Kit can tell Files which windows it is reopening (T426 and T1509).

Kit’s offer lasts seven days. Start the eight-day grace period when Files first sees an unclaimed row. Clear that date when a window is named or opened. Never age a row just because a session ended.

## Done when

- [ ] Trace a late offer, an empty first reply, a delayed session decision and a restart with the clock moved back. Preserve active or requested windows, including an offer accepted shortly before expiry.
- [ ] Exercise the grace period over restarts with a controlled clock. Explicit close still forgets the row immediately. Reclaim only obsolete window state. Keep unrelated windows, preferences, transfers and documents intact.

## Log

- 2026-12-26T14:45Z started: Checking the current Kit offer lifetime and the T1684 window lookup. I’ll compare a simulated eight-day grace period with late offers, active windows and restarts using generated state only.
- 2026-12-26T14:48Z T426 at de94dcd3d keeps set-aside windows out of the immediate reply and can defer an undecided question for five seconds. Kit 7051073c9 gives that exchange three seconds and may send no restore at all.
  - A later launch asks again. An accepted offer is exempt from normal expiry while it starts. Checking whether an eight-day Files date can conflict with the compositor’s own clock.
- 2026-12-26T14:51Z Four generated T1684 startup traces passed in the isolated host, with and without an initial empty restore on visible and windowless starts. The empty start hides the first frame, so a later loading window has no frame ID until it binds. The SQLite rows were identical before, during and after the load.
  - When active or loading, the one-browser handler returns before consulting later restore IDs. Protect every named row before that return, including names behind the front window. The local grace model now carries those claims separately.
- 2026-12-26T14:52Z The controlled clock found an unsafe cutoff without clock drift. Take the offer at second 604799 and end the session before Files hears it. With reopening enabled, T426 records a waiting window. A later sign-in on day eight can set it aside again. Files sees the same rows and no initial IDs as it would after expiry.
  - After a separate clock rollback and correction, Files reached day eight while the compositor still counted day four. Eight days can identify a candidate but cannot establish retirement.
- 2026-12-26T14:56Z Coordinator replay passed all six cases with identical evidence. The mounted Files examples exercised T1684. The timing comparison used a model of T426, without a live compositor.
  - Asked Kit how Files can distinguish a retired placement from one that can still arrive. Leave saved rows intact until an explicit close or reliable evidence of retirement.
- 2026-12-26T14:56Z Six generated checks passed on repeat with identical results. Before day eight no rows were due. At the boundary four were old enough, but two named rows and one held row left only one candidate. Only a hypothetical desktop confirmation allowed removing that one from a copy in memory.
  - Explicit close removed just its generated row and a fresh window reused the placement without inheriting its age. Session end retained the row. Preferences, unrelated windows, transfer and document stayed intact.
  - Replay and notes are in build/t1678. The launch host ran Files 70ee73461 against real SQLite. Desktop timing and sign-in were modeled from source. No schema change or production sweep.
- 2026-12-26T14:56Z blocked: Safe retirement needs Kit to confirm that a saved placement can no longer be requested, including offers accepted or set aside across sessions. Current restore replies can’t establish this. Files must also recheck pending and open window keys before retirement.
- 2026-12-26T15:03Z Kit confirmed that Files should keep the rows. After T1509 the desktop can consider answering which of the saved IDs are still held. Until that exists an empty offer cannot justify deletion.
- 2026-12-26T20:05Z OS found 47 retained window rows on the test computer. Some were created before the desktop could restore them. T1771 asks Kit for the missing distinction after T1509. No rows were removed.
- 2026-12-26T20:07Z Kit has proposed a complete list of held placements including deferred and partially accepted offers. A missing or broken answer says nothing about retirement. When T1771 settles the form, check a delayed reply across a new claim and preserve loading, open and newly reused placements.
