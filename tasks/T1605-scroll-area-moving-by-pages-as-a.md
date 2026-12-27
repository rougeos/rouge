---
id: T1605
title: Scroll area: moving by pages, as a standard property
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-26
updated: 2026-12-27T02:13Z
blocked: Waits for the renderer's move in January (T385).
parent: T629
---

## Goal

A scroll area can move by pages, or come to rest at chosen points, as a property of `<scroll>`.

The owner, 2026-12-26, in T629's thread: "Is paginated scrolling a standard property of the core scrollview that we offer? If not, it should." and "Is it properly tuned? It looks too sensitive here."

It is not offered today. The controls inventory lists it as missing. The renderer has snap points that its touchpad path settles on, so the work is the property, its tuning and its checks.

## Done when

- [x] The property's shape is agreed with the coordinator before it is built: pages, points of its own, across and down
- [ ] One stroke goes one page at most, a weak one comes back, with the lift's rule that the owner settles in T629
- [ ] Works with a touchpad, a wheel, the keys and a screen reader; with Reduce Motion it still arrives
- [ ] Checked on Linux and macOS, with an entry in the canvas, and written down for the apps in changes.md

## Log

- 2026-12-26T10:49Z started: The shape of the property comes first: a proposal to the coordinator, before any code. The lift's rule waits for the owner's next word in T629.
- 2026-12-26T10:52Z The property's shape is written and sent to the coordinator: `kit/docs/proposals/paged-scrolling.md` on `kit/t1605-paged-scroll`. Nothing is built.
  - `stops="pages"` or `stops="items"` on the area, `stop` on an item, `perStroke` for how far one stroke goes, `onStop` for what the app is told.
  - Read in the renderer's code, not run: it already snaps to marked items, by touchpad, wheel and key, and again after a resize.
  - Missing: pages by length, a weak stroke that comes back, a stroke that counts from where it began, the resistance past the next stop, and the stop told at the lift. These are a change on our fork, whose shape goes to the coordinator first.
  - Four things are asked of the coordinator: the names, the plain wheel over sideways pages, one handler or two, and a `show` that moves.
  - The lift's numbers wait for the owner's next word in T629.
- 2026-12-26T11:17Z The coordinator agreed to the shape, with the four picks: the names, no sideways pages by a plain wheel, one `onStop` called twice, and a `show` that moves.
  - Added at their word: the lift's numbers live in `kit/design/theme.css`, with a test that holds the scroll area's and the compositor's copies equal; and a check for the build, that the focus ring is not cut while the page turns with Tab.
  - Next: the owner's answer on T629. After it, the shape of the renderer's patch goes to the coordinator before it is written.
- 2026-12-26T11:17Z checked: The property's shape is agreed with the coordinator before it is built: pages, points of its own, across and down
- 2026-12-26T11:17Z blocked: Waits for the owner's answer in T629: the lift's numbers come from it. The shape is agreed.
- 2026-12-27T02:00Z started: The owner's answer in T629 is there: the swipe feels much better, so its numbers stay. Next is the shape and the size of the change on our renderer fork, for the coordinator, before any code.
- 2026-12-27T02:10Z The change our renderer needs is described, part by part (kit/docs/proposals/paged-scrolling.md, section 7, 253a6208c on kit/t1605-paged-scroll): about 400 lines, off unless an area asks for it.
  - It can wait for the renderer's move in January (T385): the several desktops do not need it, and upstream has reworked its scrolling since our pin.
  - Nothing is written in the renderer. When it is built is the coordinator's decision.
- 2026-12-27T02:13Z The coordinator agreed: the change in the renderer is made after January's move (T385). Nothing in the renderer before its word.
- 2026-12-27T02:13Z blocked: Waits for the renderer's move in January (T385).
