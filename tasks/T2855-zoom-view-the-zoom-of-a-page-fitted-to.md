---
id: T2855
title: Zoom view: the zoom of a page fitted to its width is known in the first picture
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T04:25Z
parent: T2816
---

## Goal

The example of a document's pages says "100%" in its first picture and "93%" from the second. The pages themselves are right from the first.

Found by the check of first pictures in the 83rd build, on x86_64 (kit run 52888502060, conformance-frames): a race, since the other processor passed. The 83rd build landed with it, as only the example is wrong.

The example takes the zoom from what the view tells once it has settled. An app that shows the zoom of a page fitted to its width would do the same, so the better repair may be in `ZoomView`: tell the fitted zoom with the first picture.

## Done when

- [x] The example's first picture says the zoom that it has, by the check of first pictures, repeated on both processors
- [x] An app can show a fitted view's zoom in its first picture, or the task says why only the example changes

## Log

- 2026-12-31T04:08Z started: The same check failed on arm64 in main's own run (52896288187), so it is repaired now. The example says only what is right from the first picture; the zoom and the place are said for its own check (kit/joint-84, 5e055b3bb7). Repeated 15 times on each processor, hosted
- 2026-12-31T04:13Z The first repair (the label, 5e055b3bb7) is not enough: of 15 repeats 7 failed on arm64 (gh-52898998911) and 1 on x86_64 (gh-52899006777). Something else changes after the first picture. gh-52899606527 keeps the pictures of a failure; nothing goes to main before a repair holds in the repeats
- 2026-12-31T04:18Z Found with the kept pictures (gh-52899606527): the example's page pictures are decoded beside the drawing and may come one frame after the rest. That is how Image is made to work, so the page area is declared as arriving later (ea4e3e4f05); the rest of the entry is still judged. 20 repeats on each processor: gh-52900247603, gh-52900259025
- 2026-12-31T04:24Z done
- 2026-12-31T04:25Z Why only the example changes: a fitted view tells its zoom once it is laid out, and Preview, the one app that shows a zoom, says it only when it is known (apps/preview/src/preview.tsx), so its first picture has no wrong number. The example does the same now: it says no zoom
- 2026-12-31T04:25Z checked: The example's first picture says the zoom that it has, by the check of first pictures, repeated on both processors
- 2026-12-31T04:25Z checked: An app can show a fitted view's zoom in its first picture, or the task says why only the example changes

## Result

On main (77302e8e27). The example says only what is right from the first picture, and its pages' pictures are declared as arriving later, which is how a picture is made to work. Its check passed 20 of 20 on each processor (gh-52900247603, gh-52900259025); before, 7 of 15 failed on arm64. No app was touched.
