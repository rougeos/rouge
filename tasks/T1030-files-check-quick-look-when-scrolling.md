---
id: T1030
title: Files — Check Quick Look when scrolling through a large folder of pictures
status: done
owner: t1030-pictures
area: apps
created: 2026-12-23
updated: 2026-12-23T20:47Z
parent: T650
---

## Goal

In T988 the test released published thumbnails at teardown. Files leaves them with their readers so Quick Look can hold a picture after its row leaves the screen. Check how much space they use during a long session without a harness holding old pictures.

Use the real Files listing and Kit pixel registry with generated data. Cover switching between a list and the larger grid size, keeping the selected image available after scrolling, and releasing the last view.

## Done when

- [x] Measure live and peak usage, refused foreground and background pictures and recovery in repeated passes. Separate normal collection from any forced diagnostic pass. Report the input sizes, number of visible entries and limitations.
- [x] Check whether the selected thumbnail remains valid after its row leaves the screen and whether old and newly selected images can be mixed. Report any needed change on the owning task. No persistent cache or design change.

## Log

- 2026-12-23T20:41Z assigned: t1030-pictures
- 2026-12-23T20:41Z started
- 2026-12-23T20:42Z T988 deliberately held published thumbnails. The long scroll will keep only the live listing, committed selection and hook active. The 2× list uses 32 × 32 pixels. The 96 pt grid sample uses 192 × 192. A square Quick Look picture fits 650 × 650.
  - Kit exposes the registry total through the running renderer. This headless test will count live native handles and bytes using weak references and report process RSS separately.
- 2026-12-23T20:44Z The first 200-entry rehearsal kept the original 32-pixel thumbnail when its row moved into a 192-pixel grid. The new row image used a second handle for the same file. Reselecting the same entry kept the original showing, so switches now require another file.
  - A controlled late result was released. The 1,400-entry run checks natural collection and a separate diagnostic process with forced collection.
- 2026-12-23T20:45Z The 2,000-entry trial showed the current thumbnail and one previous selection after forced collection with the browser open. Both were gone after final close and collection. Normal runs resumed into a new grid and selection with no refused request.
  - Repeating with separate foreground and background release counters and additional samples after selection changes.
- 2026-12-23T20:47Z Three natural runs over 2,000 entries with 20 visible accepted all 36,420 background and 192 foreground pictures. Both per-page runs peaked at 21.584 MiB of sampled live native handles. Peak process RSS was 188.434 MiB.
  - At two seconds after close, 3.098 to 5.910 MiB of thumbnails remained. The foreground had released. All three new grids and selections succeeded. A separate diagnostic reached zero live native handles after forced collection at both closes.
  - Quick Look kept the same thumbnail across 1,800 offscreen checks and the 32 and 192 pixel switches. No old image was published for a new selection. Up to two older thumbnails persisted while open after diagnostic collection. Do not release a selected thumbnail just because it left the table.
  - Generated pixels and controller observations only. Registry totals with actual drawing still need the integrated renderer. Evidence and reproduction are in build/t1030/README.md, summary.log and long-*.jsonl.
- 2026-12-23T20:47Z checked: Measure live and peak usage, refused foreground and background pictures and recovery in repeated passes. Separate normal collection from any forced diagnostic pass. Report the input sizes, number of visible entries and limitations.
- 2026-12-23T20:47Z checked: Check whether the selected thumbnail remains valid after its row leaves the screen and whether old and newly selected images can be mixed. Report any needed change on the owning task. No persistent cache or design change.
- 2026-12-23T20:47Z done

## Result

Reviewed the three ordinary runs and separate forced-collection trial. All 1,800 offscreen checks kept the correct selection. All 36,612 pictures in the ordinary runs were accepted.

Two seconds after close, 3.098 to 5.910 MiB of thumbnails remained. Reopening succeeded each time. The separate diagnostic released every handle after collection at both closes.

These headless controller measurements exclude rendering and decoding. They support keeping the current shared thumbnail lifetime. T650 and T524 retain the live checks.
