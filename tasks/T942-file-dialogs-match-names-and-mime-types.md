---
id: T942
title: File dialogs — Match names and MIME types without opening each file
status: queued
owner: kit coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T17:34Z
parent: T935
---

## Goal

Open and Save in Files need to show the kinds requested by an app. For instance a text filter should find note.txt and an image filter should find photo.png. The thumbnail helper does not know plain text. Asking for a list of installed apps for each path would do unrelated work.

Kit already matches names and looks up MIME types for Open With. Apps T940 needs a public way to use those rules on a list of names, including non-text names. Files keeps folders navigable and decides what to display.

## Done when

- [ ] Agree how MIME aliases, subtypes, patterns, case and non-text names match. Keep unknown types distinct from a definite match. Test mixed patterns and kinds in the same filter.
- [ ] Give Files a bounded batch operation that preserves row order and requires no file reads or grants. Measure a large folder and avoid holding up the UI when a person changes filters or navigates away.
- [ ] Tell Apps T940 how to use the operation. Verify it on both Linux targets and document it with the Kit changes.

## Log

- 2026-12-23T17:34Z The existing matcher took a median 17.63 ms to look up types for 60 names and 3,317 ms for 12,000 names on Linux arm64. This isolated test used 1,236 globs2 lines with a warm database and three repeats.
  - Matching only *.jpg took 2.09 ms for 12,000 names. Testing image/* with types already known took 0.09 ms. Avoid classification for simple patterns and reuse known results when switching filters.
