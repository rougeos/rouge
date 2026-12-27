---
id: T2009
title: Files' package: the test of an open file closed at once does not depend on who opens first
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T10:41Z
---

## Goal

On `main`'s run of the thirty-ninth, `the open file may be closed at once` (kit/packages/fs) was red once on arm64: 23, where 20 was expected.

The test closes the file while the copy goes on, opens another and expects that one to get the freed number. The copy opens its own files on another thread, and now and then that one is first.

The copy was not at fault: it keeps a descriptor of its own.

## Done when

- [x] The copy is right in every turn, and the test's own file takes the freed number in one of them
- [x] Run many times on the Mac and on both processor types with no red line that is the test's own

## Log

- 2026-12-27T08:40Z The cause is shown: 300 runs of the old test on arm64 gave 5 red ones, each `23 !== 20` as on `main`; 300 of the repaired one were right, 2 of them in the second turn (gh-52082510038). The x86_64 runs still go.
- 2026-12-27T08:41Z x86_64: 300 runs of the repaired test right, one of them in the second turn; the old one had no red in 300 there (gh-52082515755). So the race is seen on both types and the repaired test meets it.
- 2026-12-27T08:41Z checked: The copy is right in every turn, and the test's own file takes the freed number in one of them
- 2026-12-27T08:41Z checked: Run many times on the Mac and on both processor types with no red line that is the test's own
- 2026-12-27T10:41Z done

## Result

The test of a file closed at once is right in every turn. On main in 0f3579fca with the fortieth version, the whole runs green on both processor types and on macOS (kit 52090782158, desktop 52090795296).
