---
id: T705
title: Checks: the memory release's unit test fails on a busy machine
status: done
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T11:08Z
---

## Goal

The unit test of the memory release (kit/packages/react/test/release.test.mjs, T541) judges what happened and not how fast the machine is.

Its helper settle() waits 10 ms and then the test expects the closed window's tree to be gone. On a busy machine it is not gone yet: "the person's close is followed by one collection" failed 2 of 9 runs on the owner's Mac, beside other work.

A longer wait is not the fix. The tests wait for the thing itself (the tree released, the collection done), with a limit only for giving up. Where a test says that something does NOT happen yet, it compares recorded times.

## Done when

- [x] Every test of the file waits for the state it judges; no fixed wait decides a verdict
- [x] Twenty runs in a row pass on a machine kept busy, and the test still fails with the release taken out

## Log

- 2026-12-23T09:52Z started
- 2026-12-23T09:54Z The file rewritten: one test on the real clock, waiting for the collection and comparing the recorded times; the others on a stopped clock the test moves. A longer or better wait alone would not do: a test had 50 ms to act before the collection, whatever it waited for.
- 2026-12-23T09:54Z checked: Every test of the file waits for the state it judges; no fixed wait decides a verdict
- 2026-12-23T09:54Z checked: Twenty runs in a row pass on a machine kept busy, and the test still fails with the release taken out
- 2026-12-23T09:54Z Head 2d80a5fa7 on kit/t705-release-test, only the test file changed.
  - On the Mac beside 24 busy loops: the old file failed 6 of 20 runs, the new one none of 20 (0.6 s at most). The loops are stopped.
  - With the release taken out, asked at once, never held, or the closed tree not forgotten, 4 to 6 of the 7 tests fail; not asked again after an action, the one test about it.
- 2026-12-23T09:55Z assigned: t674-canvas-zoom
- 2026-12-23T09:55Z The coordinator read 2d80a5fa7: right, the stopped clock included; it is stricter than the goal asked. It lands with the next joint run, whose unit job is its first run on Linux.
- 2026-12-23T11:08Z done

## Result

On main as 604ee47b. The test waits for the state it judges and moves its own clock; its first runs on Linux passed on both processors.
