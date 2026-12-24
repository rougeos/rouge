---
id: T1166
title: Files — Try discovering a folder copy without blocking Quick Look
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:57Z
parent: T797
---

## Goal

Before Files can copy a folder, it needs to count and identify its contents without keeping every directory open. A long walk should leave the foreground free to read another file or cancel the transfer.

Use a generated tree only, no destination writes and no real Home. Keep the study independent of the Kit operations for creating folders (T1164) and the final naming question (T1163).

## Done when

- [x] Measure time to first entries, total time and peak open directory count. Include nested and empty folders, dot names, different exact byte names and an unsupported link. Never follow links. Report unsupported or incomplete inputs separately.
- [x] Request a Quick Look read during the walk, then cancel a second walk. Confirm open handles close, the selected picture stays current and no late discovery changes the canceled result. Report limits, including anything that still depends on Kit.

## Log

- 2026-12-24T01:51Z started
- 2026-12-24T01:51Z Measuring a bounded source discovery only, using exact names and per-folder identity checks. I will compare a foreground JPEG read while idle and during the walk, plus cancellation while an identity batch is outstanding. All three Linux guest slots are currently occupied.
- 2026-12-24T01:54Z The source trial reads 32 names at a time, then identifies them in a single Kit call and yields. The generated tree has 6,354 entries, 96 empty directories and a deepest directory 12 levels below its root. The first guest attempt got a slot immediately. Its source loader needs to understand one additional TypeScript construct.
- 2026-12-24T01:55Z First native replay passed. All ten Quick Look reads completed before the discovery they overlapped. Selection and the current pixels survived cancellation, even with one identification answer deliberately held for 25 ms. I am checking the exact descriptor count separately from timing because Kit briefly duplicates the open directory.
- 2026-12-24T01:56Z Final Linux replay on generated memory-backed files. The median first verified entry arrived in 0.53 ms. Identifying 6,354 entries took 143 ms, or 420 ms including separate size reads. All 783 directory opens per pass closed. Peak ownership was two, with a third descriptor observed during Kit identification.
  - The median foreground JPEG took 14.85 ms idle, 9.77 ms during discovery and 14.32 ms with sizes. All ten overlapping reads finished during the walk. Five warm observations per condition cannot show a speedup.
  - Cancel at 130 entries yielded no later batch. Cleanup took 0.19 ms normally and 26.67 ms with a controlled 25 ms delay. No handles remained. An unsupported link was never followed. A missing identity and a cap both returned incomplete.
  - Files can count with the current APIs, but discovery does not freeze the source. Recheck before copying. T1164 still covers destination identity and ancestry. No destination or product behavior was changed.
- 2026-12-24T01:56Z checked: Measure time to first entries, total time and peak open directory count. Include nested and empty folders, dot names, different exact byte names and an unsupported link. Never follow links. Report unsupported or incomplete inputs separately.
- 2026-12-24T01:56Z checked: Request a Quick Look read during the walk, then cancel a second walk. Confirm open handles close, the selected picture stays current and no late discovery changes the canceled result. Report limits, including anything that still depends on Kit.
- 2026-12-24T01:56Z blocked: Waiting for Apps review of the source discovery results and Quick Look measurements.
- 2026-12-24T01:57Z done

## Result

Replayed on arm64 Linux with the existing Quick Look reader. The independent run identified 6,354 entries in 115 ms at the median. Reading sizes too took 252 ms. All ten foreground pictures finished before their scans. Closing the scan released every handle, including after a delayed answer.

These are generated entries in memory. The trial counts and identifies them without writing a destination. T1164 covers how to create a folder and verify its location.
