---
id: T874
title: Lists: show a given row at the top
status: done
owner: t251-fonts
area: kit
created: 2026-12-23
updated: 2026-12-23T18:08Z
---

## Goal

A list can be moved so that one row, such as a section's header, is the first in view.

Today `native.show` centers a row or brings it into view. An app that wants it at the top works out the offset from the rows' heights, which is right only when every row has the list's one height.

Smallest example: `native.show(list, { top: "food" })`.

Blocks nothing. The emoji picker (T616) works its offsets out, and had to make its headers as high as its rows for it. Every list with sections would repeat that.

T549 (a saved scroll position) is another need: it gives back an offset, not a row.

Found in T616, `kit/docs/proposals/emoji-picker.md`, section 8.

## Done when

- [x] native.show puts a template list's row, by its key, at the list's top, right with rows of several heights and with a padding above them
- [x] The row stands clear of the list's scroll fade
- [x] A behaviour check covers it, and kit/docs/lists.md and kit/docs/changes.md say so

## Log

- 2026-12-23T15:29Z started
- 2026-12-23T15:30Z assigned: t251-fonts
- 2026-12-23T15:33Z The words an app would write are with the Kit coordinator; nothing is built before the answer.
  - `native.show(list, { top: key })`, one more place beside `{ row }` and `{ visible }`, so it also works in `initialScroll`.
  - No change to the renderer is needed: it can already put a row's top at a given distance from the list's edge.
  - Open: standing clear of the whole fade puts the emoji picker's header up to 32 pt lower than in the picker the owner approved, which leaves 8 pt.
- 2026-12-23T15:33Z The Kit coordinator settled the words: `{ top: key, inset?: number }`.
  - Without `inset` the row stands clear of the whole fade; with it, its top stands that many points below the edge.
  - The emoji picker then passes 8, so the look the owner approved does not change. Building on `kit/t874-list-top`, from `kit/pin-land`.
- 2026-12-23T15:39Z Built on `kit/t874-list-top` (d46b5cba6), from `kit/pin-land`; nothing has compiled it yet.
  - The emoji picker now asks for `{ top, inset: 8 }` instead of working the offset out from its rows' heights, so its place stays the one the owner approved.
  - The check `list-top` has rows of three heights with a padding above them, and judges every drawn frame.
  - One hosted run checks it together with T872, whose branch is on top of it.
- 2026-12-23T16:14Z The hosted run of T874 and T872 together (51371501834, at 182c1583c) passed but for four checks, one of them T874's.
  - `list-top.first` had a wrong expectation of mine: in a list with no fade, the first row asked for at the top goes to the top, so the padding above it is scrolled past, as for any other row.
  - The other seven `list-top` checks passed. The check now holds that, and a new case holds the fading list's first row at 12 pt, where the list starts (7d4feb58a).
  - T874 gets a run of its own, since T872 now waits for a change in the renderer.
- 2026-12-23T17:14Z The hosted run (51378933174, at 7d4feb58a) is green on arm64, macOS and x86_64.
  - All eight `list-top` checks passed on both Linux architectures.
  - Main's batch of 2026-12-23 is merged (1cbe4ef23, not compiled yet). It goes into the coordinator's joint tree without the new renderer, whose run is the one to land on.
- 2026-12-23T17:14Z checked: native.show puts a template list's row, by its key, at the list's top, right with rows of several heights and with a padding above them
- 2026-12-23T17:14Z checked: The row stands clear of the list's scroll fade
- 2026-12-23T17:14Z checked: A behaviour check covers it, and kit/docs/lists.md and kit/docs/changes.md say so
- 2026-12-23T18:08Z done

## Result

On main in 0b828981e. native.show puts a given row at the top of a list.
