---
id: T1010
title: Files — Follow a PDF from a selected row into Quick Look
status: queued
owner: Files pictures agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:01Z
parent: T650
---

## Goal

T988 measured the full picture read for JPEGs. Check the first page of an ordinary PDF and a slower multipage document with generated data on Linux. Find what is missing before drawing. Keep the existing design under review in T650.

## Done when

- [ ] Follow the Files selection through the real read and the sandboxed helper. Measure first page and switches with idle and busy thumbnail slots. Identify which stages actually ran and report any missing dependency.
- [ ] Check rapid changes of selection, closing during a read and same-name replacement while a page is loading. Check that the current selection gets its own page and that the earlier reads release their resources. Leave real window verification with T102.
