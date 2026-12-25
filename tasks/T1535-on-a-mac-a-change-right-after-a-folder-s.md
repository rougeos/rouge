---
id: T1535
title: On a Mac: a change right after a folder's watch begins can be missed
status: in-progress
owner: t1535-mac-watch
area: kit
created: 2026-12-25
updated: 2026-12-25T09:52Z
---

## Goal

The reader of the person's standard folders (kit/packages/system/src/standardFolders.ts) watches each folder before it looks at it, so that no change falls between the two. That holds where a watch counts from the call on.

On macOS it does not always. Measured on 2026-12-25 with Node's fs.watch on a new folder and a change made soon after, 40 times each:

- macOS: 10 changes were not told 5 ms after the watch, 6 at 20 ms, 1 at 100 ms, none at 0 ms.
- Linux: none, at all four.

So our own system is right, and an app of ours on a Mac can show an old folder until the next change. It was found by the package's own test ("changes are followed"), which failed once in a plain run on a Mac, waiting for a file made right after the watch began.

A way to look at first: on macOS only, one more read a little after the last new watch, and none after that.

## Done when

- [ ] On a Mac, a change made at any moment after the first read of the standard folders is followed; the gap is made on purpose in a test that was seen to fail
- [ ] On Linux nothing changes: no further read, and none at rest
- [ ] Each other place in the framework and the apps that follows a folder through Node is looked at for the same gap, and named here

## Log

- 2026-12-25T09:52Z assigned: t1535-mac-watch
- 2026-12-25T09:52Z started
