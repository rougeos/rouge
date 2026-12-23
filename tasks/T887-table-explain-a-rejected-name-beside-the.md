---
id: T887
title: Table — Explain a rejected name beside the inline editor
status: queued
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T15:26Z
parent: T634
---

## Goal

In the Files rename sample, rename Book list.txt to Projects and press Return. A folder already uses that name. The field stays outlined, but the explanation is twelve rows away. On a short window it is easy to miss.

TableEdit exposes isInvalid. Files has no public way to put a message next to that field. Please support feedback attached to the editor without making Files guess a private test ID or calculate the position of a scrolled row. T634 has a generated example and T854 records the review.

## Done when

- [ ] Keep the duplicate name visible beside the field at 680 × 360. Preserve focus, the draft, keyboard actions and the positions of other rows.
- [ ] Check the top and bottom rows as the table scrolls. Clear the warning on correction, cancel or end of editing. Tell Apps how to use it in T634.
