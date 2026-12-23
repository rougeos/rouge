---
id: T793
title: System values: a helper that ends late must not clear a newer one's values
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T12:14Z
---

## Goal

Found while the Settings app was built (T498): an app that leaves a page and comes back quickly loses the value it had.

A helper that was told to end (the last watch of its family ended) is still running for a moment. A new watch starts a second one, which gives its values. When the first then ends, @rouge-kit/system makes every value unknown again, starts a third helper after a second, and leaves the second one's input open at the end.

Two smaller limits in the same place, for the battery: the power helper waits without end when its first connection to the system bus or its subscription fails, and a missing answer to 'is there a battery' reads as 'there is none'.

## Done when

- [ ] A helper that is no longer its family's says nothing: its end and its late lines change no value, start no other and answer no write of the newer one. A test with two helpers whose ends cross fails on the code of before
- [ ] Leaving and coming back ten times quickly ends with one helper, and the last watch's end leaves none
- [ ] The power helper tries again by itself when its first connection or subscription fails, and a battery that was not said to be absent is unknown, not absent

## Log

- 2026-12-23T12:14Z started
