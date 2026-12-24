---
id: T1410
title: Files — Show where a move needs attention in the transfer window
status: queued
owner: Files transfers design agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:59Z
parent: T797
---

## Goal

The current transfer design says Moved for every completed move. T1405 reproduced eight cases where the file moved but its destination had changed. The person needs to know that the move finished and where to look, without a suggestion to repeat it.

Try the two uncertain outcomes in a separate design sample beside the existing speed examples. Keep the requested destination and name recognizable in the compact and separate views.

## Done when

- [ ] Show a completed move that could not be verified and one whose destination changed. Use the actual transfer field and localized components. Preserve the regular grouped, collapsed and separate examples. No file operations or new business logic.
- [ ] Read the off-screen samples with the existing design. Only register the additional entry in T797 after review. Window checks and landing wait for design approval.
