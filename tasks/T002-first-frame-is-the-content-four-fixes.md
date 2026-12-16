---
id: T002
title: First frame is the content: four fixes from the Files prototype
status: done
owner: components agent
area: kit
created: 2026-12-16
updated: 2026-12-16T22:45Z
---

## Goal

Files showed four places where a frame was not the final one (D70): a placeholder frame on switching to a canvas entry with a database, a list that could not be built already scrolled, a list whose scroll could not be set with its data, and a keyboard move drawn a frame before its scroll.

## Log

- 2026-12-16T22:45Z started
- 2026-12-16T22:45Z done

## Result

All four on `main`, each with a check on drawn frames that fails on the old behavior. The cost is honest switch times: 53 to 63 ms to the Files entry's content on Linux, 75 to 104 ms for the 10,000-row folder.
