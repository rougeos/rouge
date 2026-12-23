---
id: T767
title: Files — Keep visible thumbnails and Quick Look in sync in each view
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:45Z
parent: T650
---

## Goal

Connect the T711 in-memory queue to the committed selection from T732. Each browser or dialog owns its visible rows and updates its own Quick Look item. Scroll and thumbnail arrival must leave the foreground read alone.

Use generated content with the combined Kit reader. Keep the live design samples and storage unchanged.

## Done when

- [ ] Connect the actual visible queue and selected item in a nonvisual controller. Exercise the browser, Open and Save with two shared background slots. Show the same selection can receive a late thumbnail without reopening the file or losing its identity.
- [ ] Verify scrolling, dismissal, a replacement at the same name, a closed request and a failed background read. No stale picture, duplicate open, loop or lost Save draft. Account for handle and picture ownership.
- [ ] Review and land the nonvisual change after its dependencies and both Linux checks. Keep owner-facing verification in T650 and T524.

## Log

- 2026-12-23T11:41Z started: Reviewing T711 and T732 on 0c180092d and their shared controller lifecycle. The trial uses generated files only, with no visual or storage changes.
- 2026-12-23T11:43Z T711’s queue already gives each view independent rows and shares two slots. T732 already preserves the showing across a late thumbnail. Connecting the two in the existing controller, with the listing as a separate input because Table can omit unchanged visible keys after replacement.
  - Copied the T711 package setup for checking in isolation with T102 b68b1d7c6 and T726 1d50f40bd. No separate build or Linux slot.
- 2026-12-23T11:45Z First isolated typecheck and four controller tests passed. With two occupied background slots, cancelling Open held its slot until the delayed result was released. Save then ran, kept the draft through noRoom, and did not retry. The browser got a thumbnail after opening and kept its showing and thumbnail while scrolling.
  - Replacing the same name canceled the old request and made a new showing without another table report. The old result was released. Dismissing the panel let the table finish. Checking with Kit’s own nonvisual picture hook next.
