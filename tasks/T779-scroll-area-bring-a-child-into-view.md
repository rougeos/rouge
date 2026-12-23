---
id: T779
title: Scroll area: bring a child into view, sideways too
status: in-progress
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T12:37Z
---

## Goal

A scroll area can bring one of its children into view, sideways as well as up and down.

Files' columns view (T776) needs it: a folder opened in the last column adds a column at the right, and the keyboard moves to a column that may be out of sight.

Today a scroll area can be shown at its start or its end only from top to bottom, and only a list can bring one of its rows into view.

## Done when

- [ ] In a scroll area that scrolls sideways, start and end mean its left and right ends
- [ ] A child named by its key is brought into view by the smallest move, along both axes, in the frame that draws the change that added it
- [ ] Moving the keyboard's focus into a child that is out of sight brings it into view, or it is written why an app does that itself
- [ ] Checked on both architectures and on macOS; protocol.md and changes.md say it; Files' columns sample uses it

## Log

- 2026-12-23T11:58Z started
- 2026-12-23T12:00Z The design is sent to the coordinator. No renderer patch is needed: it already brings an element into view along both axes.
  - Planned: start and end of a sideways area, native.reveal(ref), and native.focusFirst(ref), which also brings the element into view.
  - Read, not run: a plain focus by code does not bring its target into view; Tab does.
- 2026-12-23T12:07Z Built on kit/t779-scroll-into-view (02a1337e4): start and end of a sideways area, native.reveal, native.focusFirst, their tests and docs, and the part scroll-into-view, which the workflow's macOS job runs too.
  - Nothing has run yet but the type check. One remote job is queued: the new check against main's code, then with the change.
- 2026-12-23T12:37Z First remote job (20261223-120712-8acf): with the change the new check passes 3 runs of 3, 9 results each, and the core's tests, lists, menu-ring, commands, assistive and table-in-view pass. The focus check under our compositor was not judged (no compositor binary there).
  - The job itself ended failed, both times by the job's script:
  - pan-both was given no scroll tracer, so it is not judged yet; and on main's code the app stopped at the first missing call, so the two sideways ends were not measured there.
  - A short second job does those two.
