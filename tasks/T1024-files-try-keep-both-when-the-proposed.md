---
id: T1024
title: Files — Try Keep Both when the proposed name is taken
status: done
owner: t1024-keep-both
area: apps
created: 2026-12-23
updated: 2026-12-23T20:33Z
parent: T797
---

## Goal

The T797 canvas supplies an example name for Keep Both. The real transfer queue accepts a new name and leaves existing files in place. Rehearse the connection with a generated folder, including two conflicts shown at once.

Check a destination that changes while the person is deciding. Respect the exact target the person saw. Keep the existing question and choices on the design branch unchanged.

## Done when

- [x] Exercise a copy and same-volume move with a competing file appearing under the proposed name, a repeated answer from a second view and a folder changed during the question. An earlier answer must never start another attempt or silently pick a different name.
- [x] Compare sample naming with hidden, long, multi-extension and non-text names and existing lookalikes. Record what can be applied safely with the current queue and where a new decision or change is required. Use generated scratch files only.

## Log

- 2026-12-23T20:27Z started: Tracing existing Keep Both checks, the T797 examples and the exact bytes the queue gives Kit. Rehearsing with generated folders in Linux tmpfs and T1020’s real shared controller.
- 2026-12-23T20:28Z All 85 existing producer, queue and live-controller checks passed locally. They cover stale attempts, source and folder replacements, invalid names, editable conflicts and byte names. The untested link is the displayed alternative when another entry claims it before confirmation.
  - T797 hardcodes two names. I will treat them as examples, record the bytes passed to the real Kit operations and verify the resulting directory rather than adopt a naming rule.
- 2026-12-23T20:30Z On arm64 tmpfs, another writer claimed both example names. The two real Kit operations returned exists for exactly the proposed names. Repeated answers from the other view did nothing. Only a fresh pair of explicit targets committed.
  - A second conflict has name equal to the source and targetName equal to the attempted destination. T797’s sample instead changes name on success, so the live details and completion text need to use targetName for the destination.
- 2026-12-23T20:32Z The final rehearsal covered 71 scenarios and 288 native calls. All 24 paired competitions kept existing files intact. Each of 24 simultaneous same-target races had one winner and a new conflict. Four attempts with replaced parents stopped with ESTALE. Same-volume moves kept their inode.
  - A different proposal within one attempt has no queue identity. The earlier callback can win. Sharing an exact offer and retiring it on change in scratch suppressed both obsolete answers. The real acceptance path still needs that binding.
  - A raw byte label passed as text created a different name. Exact keys worked beside literal lookalikes. Both operations accepted 254 bytes and rejected 256 with ENAMETOOLONG here. Hidden and compound suffix placement remain design choices. Evidence in build/t1024/README.md and repeat.log. The earlier native pin predates the disk progress change. No UI or production edits.
- 2026-12-23T20:32Z checked: Exercise a copy and same-volume move with a competing file appearing under the proposed name, a repeated answer from a second view and a folder changed during the question. An earlier answer must never start another attempt or silently pick a different name.
- 2026-12-23T20:32Z checked: Compare sample naming with hidden, long, multi-extension and non-text names and existing lookalikes. Record what can be applied safely with the current queue and where a new decision or change is required. Use generated scratch files only.
- 2026-12-23T20:33Z done

## Result

Reviewed 71 scenarios and 288 native calls in an isolated Linux arm64 trial. When both jobs requested the same destination, exactly one succeeded in all 24 races. Replaced folders stopped both operations.

A withdrawn proposal can still win before a new attempt starts. T1027 follows the successful control with shared proposals and exact file names. The window and real disk remain untested.
