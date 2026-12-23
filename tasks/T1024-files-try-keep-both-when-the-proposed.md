---
id: T1024
title: Files — Try Keep Both when the proposed name is taken
status: in-progress
owner: t1024-keep-both
area: apps
created: 2026-12-23
updated: 2026-12-23T20:30Z
parent: T797
---

## Goal

The T797 canvas supplies an example name for Keep Both. The real transfer queue accepts a new name and leaves existing files in place. Rehearse the connection with a generated folder, including two conflicts shown at once.

Check a destination that changes while the person is deciding. Respect the exact target the person saw. Keep the existing question and choices on the design branch unchanged.

## Done when

- [ ] Exercise a copy and same-volume move with a competing file appearing under the proposed name, a repeated answer from a second view and a folder changed during the question. An earlier answer must never start another attempt or silently pick a different name.
- [ ] Compare sample naming with hidden, long, multi-extension and non-text names and existing lookalikes. Record what can be applied safely with the current queue and where a new decision or change is required. Use generated scratch files only.

## Log

- 2026-12-23T20:27Z started: Tracing existing Keep Both checks, the T797 examples and the exact bytes the queue gives Kit. Rehearsing with generated folders in Linux tmpfs and T1020’s real shared controller.
- 2026-12-23T20:28Z All 85 existing producer, queue and live-controller checks passed locally. They cover stale attempts, source and folder replacements, invalid names, editable conflicts and byte names. The untested link is the displayed alternative when another entry claims it before confirmation.
  - T797 hardcodes two names. I will treat them as examples, record the bytes passed to the real Kit operations and verify the resulting directory rather than adopt a naming rule.
- 2026-12-23T20:30Z On arm64 tmpfs, another writer claimed both example names. The two real Kit operations returned exists for exactly the proposed names. Repeated answers from the other view did nothing. Only a fresh pair of explicit targets committed.
  - A second conflict has name equal to the source and targetName equal to the attempted destination. T797’s sample instead changes name on success, so the live details and completion text need to use targetName for the destination.
