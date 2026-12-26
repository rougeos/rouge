---
id: T872
title: Lists: press and hold on part of a row
status: done
owner: t251-fonts
area: kit
created: 2026-12-23
updated: 2026-12-23T18:49Z
---

## Goal

A row of a template list, or a part of it, can answer a press that is held.

Today a template row takes `onPress` only; anything else is an error at the first render.

Smallest example: `<Cell onPress={insert} onLongPress={openTones}>` in a `TemplateList` row.

Blocks: press and hold on an emoji for its skin tones, in the emoji picker (T616). Until then the tones open with Option and a click, or Option and Return.

Found in T616, `kit/docs/proposals/emoji-picker.md`, section 8.

## Done when

- [x] A press held 500 ms on a cell of a template list's row calls the cell's onLongPress and not its onPress; a shorter press calls onPress only
- [x] A press that becomes a scroll or leaves the cell calls neither
- [x] A behaviour check covers the three cases, and kit/docs/lists.md and kit/docs/changes.md say so

## Log

- 2026-12-23T15:30Z assigned: t251-fonts
- 2026-12-23T15:33Z The words an app would write are with the Kit coordinator, sent together with T874's; nothing is built before the answer.
  - `onLongPress` beside `onPress`, on any element and so on a part of a template row. The renderer already has the held press.
- 2026-12-23T15:39Z started
- 2026-12-23T15:39Z Built on `kit/t872-long-press`, on top of T874's branch; nothing has compiled it yet.
  - The check `long-press` uses a real pointer: a short press, a held one, one that scrolls, one that leaves the cell, one that moves inside it, and a panel opened by the hold that must survive the release.
  - One hosted run, Linux on arm64 and macOS, checks both tasks.
- 2026-12-23T16:14Z The hosted run (51371501834, at 182c1583c): `long-press.held`, `.held-only` and `.panel` failed: the held press is never called.
  - The cause, by reading: in a window at rest, a timer that comes due polls first and draws only for work that waits. The renderer does not count an armed hold as such work, and a hold fires only within a frame.
  - So T872 needs a small change in the renderer, which I had said it did not. Next: the change as a proposed patch, tried on a hosted job.
- 2026-12-23T16:25Z The proposed change in the renderer works (`kit/patches/rune/proposed/input-timers-at-rest.patch`; hosted job gh-51379264985, a trial).
  - As pinned, in the same job: `long-press.held`, `.held-only` and `.panel` failed, no call in 2 s.
  - With the change: `.held` is called after 0.507 s and `.held-only` after 0.515 s, once, with nothing on release.
  - `.panel` was not judged: my check could not read its calls once the hold had opened a modal panel. Corrected (ec83c1a71) and running again.
  - The Kit coordinator makes the commit on the fork and moves the pin; T872 lands with it.
  - The branch is merged with main (24456ff51).
- 2026-12-23T16:36Z Second hosted job (gh-51381219470, a trial, the renderer's change built in): the held press was called every time, 15 of 15, 0.506 to 0.517 s after the press.
  - `long-press.panel` still failed: the panel opened and stayed open after the release, but the check compared the pointer's place on the display with the panel's place in the window. Corrected (29a4ed346); a third job judges it.
  - The patch has its note in `kit/patches/rune/README.md`. Only the mouse's held press was tried; a finger's hold, a key sequence's and a paste's timeout are read from the source.
- 2026-12-23T16:50Z Third hosted job (gh-51383636235, a trial, the renderer's change built in): all eight `long-press` checks passed, three times of three. The held press came 0.507 to 0.511 s after the press.
  - The renderer's change is on the fork's work branch `in-pin-e` (978875d4), not in the pin yet.
  - The branch is at 081be6562. It waits for the coordinator's joint run with the new pin; until the pin moves, `.held`, `.held-only` and `.panel` fail on it.
- 2026-12-23T17:14Z Main's batch of 2026-12-23 is merged (9ab882239, not compiled yet). It goes into the coordinator's joint tree with the renderer's next version, whose run is the one to land on.
- 2026-12-23T18:31Z On main in cedc0cd57, with the renderer's version that has the change (f17fb003).
  - Tree B's run (51398035679, job behaviour-1 on arm64): all eight `long-press` checks passed. The held press came 0.506 to 0.508 s after the press; the press that scrolled or left the cell called neither.
  - x86_64 of that run is still going, and `long-press` has not been judged there before. I read it when it ends.
  - As before: only the mouse's hold on Linux is tried. A finger's hold and macOS are not.
- 2026-12-23T18:31Z checked: A press held 500 ms on a cell of a template list's row calls the cell's onLongPress and not its onPress; a shorter press calls onPress only
- 2026-12-23T18:31Z checked: A press that becomes a scroll or leaves the cell calls neither
- 2026-12-23T18:31Z checked: A behaviour check covers the three cases, and kit/docs/lists.md and kit/docs/changes.md say so
- 2026-12-23T18:31Z done
- 2026-12-23T18:49Z x86_64 of tree B's run (51398035679, behaviour-1): all eight `long-press` checks passed there too, and T874's eight `list-top` checks.

## Result

On main (cedc0cd57 and the renderer's pin): a press held on part of a row is an event of its own, after half a second. 8 of 8 checks. A finger's hold and macOS were not tried. Read in run 51398035679 on arm64 and macOS.
