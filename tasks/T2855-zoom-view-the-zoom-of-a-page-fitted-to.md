---
id: T2855
title: Zoom view: the zoom of a page fitted to its width is known in the first picture
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T03:45Z
parent: T2816
---

## Goal

The example of a document's pages says "100%" in its first picture and "93%" from the second. The pages themselves are right from the first.

Found by the check of first pictures in the 83rd build, on x86_64 (kit run 52888502060, conformance-frames): a race, since the other processor passed. The 83rd build landed with it, as only the example is wrong.

The example takes the zoom from what the view tells once it has settled. An app that shows the zoom of a page fitted to its width would do the same, so the better repair may be in `ZoomView`: tell the fitted zoom with the first picture.

## Done when

- [ ] The example's first picture says the zoom that it has, by the check of first pictures, repeated on both processors
- [ ] An app can show a fitted view's zoom in its first picture, or the task says why only the example changes
