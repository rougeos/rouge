---
id: T932
title: Files — Queue a selection of same-volume moves together
status: queued
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:16Z
parent: T797
---

## Goal

A successful move changes both folders and can invalidate the next selected row. Check the rows together before the first rename. Keep the result of each job separate once work begins.

Use the existing T846 rename checks. Respect any operation that committed before cancellation. Leave folder moves, cross-volume removal and the T797 design round unchanged.

## Done when

- [ ] Reproduce a fast rename changing the displayed folders while other selected files are still being checked. Measure how many jobs reach the queue with independent starts and with one selection.
- [ ] Reuse the T930 admission path for regular files. Reject an invalid selection before dispatch. Verify the original source and both parent folders for each attempt, cancellation, Quit, byte names and a conflict without overwriting.
- [ ] Exercise actual same-volume renames on both Linux targets and inspect the resulting files before landing. Keep the existing refusal for a different volume and never copy then delete.
