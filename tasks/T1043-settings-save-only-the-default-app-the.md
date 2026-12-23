---
id: T1043
title: Settings — Save only the default app the person chose
status: in-progress
owner: Settings defaults agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:05Z
parent: T645
---

## Goal

Use the saveDefaultApp proposal from Kit T625 with the T1012 Default Apps controller. A person explicitly chooses a handler from the current list. Following a link, opening a page, searching or refreshing must leave preferences alone.

Keep the page design, reset and installed tests separate. Exercise the public reader and writer with a controlled host and generated replies. Never change a real preference in this check.

## Done when

- [ ] Accept an explicit choice only for the current kind and an app it offers. Check stale presses, double submission, switching types and a new invitation while saving. A late answer must never change another selection.
- [ ] Read back the current list after a save, including the web choice. Distinguish a removed handler, unknown type, unreadable choices, failure, unavailability and uncertain delivery. Never automatically write twice. No invitation alone can write.
- [ ] Review controller tests and types against the proposed interface. Verify the agreed Kit writer and Settings changes together on both Linux architectures before landing.

## Log

- 2026-12-23T21:04Z started
- 2026-12-23T21:05Z Read D506, D234 and T625 at 6a43907ff. Explicitly saving a sole handler is valid. HTTPS is the only browser write. A timed-out write may still land and a failed browser save can be partial. Will replace any earlier pending list with a fresh read after completion, never retry the write automatically.
