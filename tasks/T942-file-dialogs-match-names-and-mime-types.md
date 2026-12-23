---
id: T942
title: File dialogs — Match names and MIME types without opening each file
status: done
owner: kit coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T20:00Z
parent: T935
---

## Goal

Open and Save in Files need to show the kinds requested by an app. For instance a text filter should find note.txt and an image filter should find photo.png. The thumbnail helper does not know plain text. Asking for a list of installed apps for each path would do unrelated work.

Kit already matches names and looks up MIME types for Open With. Apps T940 needs a public way to use those rules on a list of names, including non-text names. Files keeps folders navigable and decides what to display.

## Done when

- [x] Agree how MIME aliases, subtypes, patterns, case and non-text names match. Keep unknown types distinct from a definite match. Test mixed patterns and kinds in the same filter.
- [x] Give Files a bounded batch operation that preserves row order and requires no file reads or grants. Measure a large folder and avoid holding up the UI when a person changes filters or navigates away.
- [x] Tell Apps T940 how to use the operation. Verify it on both Linux targets and document it with the Kit changes.

## Log

- 2026-12-23T17:34Z The existing matcher took a median 17.63 ms to look up types for 60 names and 3,317 ms for 12,000 names on Linux arm64. This isolated test used 1,236 globs2 lines with a warm database and three repeats.
  - Matching only *.jpg took 2.09 ms for 12,000 names. Testing image/* with types already known took 0.09 ms. Avoid classification for simple patterns and reuse known results when switching filters.
- 2026-12-23T17:34Z started
- 2026-12-23T17:37Z The shape is settled with Apps and the coordinator: `matchFilters(names, filters, { signal })` in `@rouge-kit/apps`, all filters in one call.
  - The answer is a bit for each name and filter, at most 256 filters, plus one bit for a name whose kind the MIME database does not know.
  - The rules are the ones of Open With. The matcher gets an index by ending, so Open With is faster too.
  - One rule needs care: every kind counts as application/octet-stream, so `application/*` would fit every file. A filter will not follow that step for a wildcard.
- 2026-12-23T17:42Z The matcher, the native call, the package's call, tests and docs are written in the branch, not compiled yet. The first compile waits for the coordinator's word on pushing the branch.
- 2026-12-23T17:48Z Pushed: the matcher (30ec50118), and application/* no longer standing for every file in an app's kit.opens (aa1ecccba, the coordinator's ruling). First compile, tests and measurement: gh-51398604396. Rules taken out one at a time: gh-51398623764.
- 2026-12-23T17:56Z First measurement, arm64 hosted runner, optimized module (gh-51398604396, aa1ecccba): 12,000 names against one kind 9.3 ms, eight mixed filters 9.9 ms, 256 kinds 10.1 ms, one pattern 2.2 ms; the target was 30 ms. On the caller's thread 0.9 to 1.7 ms. 65,536 names: 42 to 47 ms.
  - Past the target: 256 filters of 8 patterns each, 125 ms for 12,000 names. Patterns written to be slow, against names of 240 letters, were still running when canceled after 20 s; the work is on its own thread and ends when canceled.
  - Red in that job: two of the new checks removed their list of kinds before they ran, and one older check of openFile saw the shell's own pipe. All three are repaired in the checks, not the code (a8f5cb8df, beb29fa82).
  - An entry of a filter is now at most 255 bytes, as a name is.
  - The repaired head a3a7eb578 runs now, with the changed Rust test's faults.
- 2026-12-23T18:08Z Ready for the coordinator: a3a7eb578 on kit/t625-default-apps, arm64 only.
  - Checks (gh-51400260314) passed, the package's tests three times over. The 4 faults on patterns (gh-51400278079) are caught, the one that was missed before among them; the other faults were caught on aa1ecccba (gh-51398623764).
  - Speed as in the entry above: within the target of 30 ms for 12,000 names with ordinary filters, over it (125 ms) with 256 filters of 8 patterns each.
  - Not checked: x86_64 and the tree merged with main.
- 2026-12-23T19:11Z arm64 read in the joint tree (run 51407557066, 3703f545c): the filters' checks pass, in the core, in the package and in Files' own dialogs. x86_64 is still running.
- 2026-12-23T19:34Z done
- 2026-12-23T20:00Z checked: Agree how MIME aliases, subtypes, patterns, case and non-text names match. Keep unknown types distinct from a definite match. Test mixed patterns and kinds in the same filter.
- 2026-12-23T20:00Z checked: Give Files a bounded batch operation that preserves row order and requires no file reads or grants. Measure a large folder and avoid holding up the UI when a person changes filters or navigates away.
- 2026-12-23T20:00Z checked: Tell Apps T940 how to use the operation. Verify it on both Linux targets and document it with the Kit changes.

## Result

On main in 2b44a0469, with T646. Read on Linux arm64, x86_64 and macOS (kit run 51407557066).
