---
id: T2792
title: Scrolling: an area with role none still takes a drag
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T14:03Z
---

## Goal

Found with T2778: a `<scroll>` given `role="none"` takes no drag, without a word in the log. An empty list did not stretch for that reason.

Nothing shipped depends on it today; the empty list leaves the role out. An app's author would not guess it.

## Done when

- [ ] A scroll area with role="none" scrolls and stretches under a trackpad and a touch drag as one without a role does, or the type refuses that role on it and the scrolling page says why
- [ ] A check covers it
