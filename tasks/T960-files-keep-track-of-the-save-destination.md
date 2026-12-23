---
id: T960
title: Files — Keep track of the Save destination while confirming a replacement
status: queued
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:13Z
parent: T659
---

## Goal

Check what Files knows about the destination when it shows a Save name or asks to replace an existing file. T946 observes a selection in Open. Typing or accepting a suggested Save name does not select a row.

Use a generated Home and the internal chooser. Try an identity check against the full listing, including when a filter hides the existing file. A new file appearing after a check for absence must be distinguishable from an unchanged destination.

This trial supplies evidence for Kit T935. It does not decide T929 or give an app access.

## Done when

- [ ] Reproduce a changed file, a new name taken, a missing file and a changed parent before confirmation. Distinguish identity unavailable from an error. Check typed and suggested names and delayed replies.
- [ ] Compare when to observe the name and folder. Measure calls and elapsed time during typing. Verify that edits, navigation, cancellation and concurrent choosers keep the results separate.
- [ ] Review the evidence with Kit and record the next step in T659. Leave the choice of response on replacement in T929.
