---
id: T1915
title: Images for people: nothing of the test session, checked before the desktop goes in
status: in-progress
owner: t1888-crashes
area: os
created: 2026-12-27
updated: 2026-12-27T07:22Z
---

## Goal

When the desktop first goes into an image for people, nothing of the test session goes with it, and a check says so.

Today no image for people carries the desktop at all: the list of what they must not carry names it. That line goes on the day the desktop is let in, so the check has to be there before.

## Done when

- [ ] The test session's element is on the list of what an image for people must not carry
- [ ] The image job looks in the finished image: no unit, script or drop-in starts the compositor with a test option, and a made-up fault turns it red

## Log

- 2026-12-27T07:18Z assigned: t1888-crashes
- 2026-12-27T07:18Z Starts now, on top of the tenth joint branch, by the author of the crash check.
- 2026-12-27T07:18Z started
- 2026-12-27T07:21Z Check written: the test elements and paths are in product-absent, and the lint job reads each product image for test options; self-test passes locally; a branch run is under way.
- 2026-12-27T07:22Z Read by the coordinator: the list and the check are accepted; its first run on real images is under way. The person's parts and the test's share one element today; their separation is a task of its own.
