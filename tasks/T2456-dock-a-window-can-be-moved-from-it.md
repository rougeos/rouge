---
id: T2456
title: Dock: a window can be moved from it
status: in-progress
owner: t2395-grid-frame
area: kit
created: 2026-12-28
updated: 2026-12-29T01:40Z
parent: T780
---

## Goal

A person can move a window from the dock, also one whose app has stopped answering.

This is decided (D202, 2026-12-21). The owner's words then: "I think we should at least do C (let dock + window overview move the window), and maybe let stuck windows be moved anywhere in the window."

Today the dock's menus have nothing for it. A window can be moved by its frame, and by a drag anywhere in it while its app does not answer.

To be proposed first: which line of the menu begins it, and how the window then follows the pointer or the arrow keys until a press.

## Done when

- [ ] A window can be moved from the dock, also when its app has stopped answering
- [ ] How it looks and what the line is called is seen by the owner

## Log

- 2026-12-29T00:00Z The proposal is with the coordinator: a line "Move Window" in an app's menu in the dock, for the window used last.
  - The window comes to the front and the pointer goes to its top edge and holds it. A press or Return puts it down, Escape puts it back, the arrow keys move it.
  - The drag that exists does the rest and asks nothing of the app. It lacks a form without a held button, the keys, and the dock's word for it.
  - Nothing is built before the answer. The owner would settle the line's name and that the pointer goes to the window.
- 2026-12-29T00:05Z assigned: t2395-grid-frame
- 2026-12-29T00:05Z The proposal is taken: the line is called Move Window, and the pointer goes to the window. Both can be changed after the owner has seen it. It is built for the sixty-ninth.
- 2026-12-29T00:15Z started
- 2026-12-29T00:27Z Begun for the 69th by t2395-grid-frame, on kit/t2456-move-window (8f21cbd6f3, from kit/joint-68).
  - Both halves are written: the compositor's move with no button held (src/dock_move.rs), the dock's word "move", the line "Move Window" in an app's menu, and what a screen reader is told.
  - The first runs are going: gh-52416899698 (the compositor's tests and steps), gh-52416915023 (types, packages, the shipped dock).
- 2026-12-29T01:04Z The move works, in the compositor and from the shipped dock.
  - On x86_64, both renderers, merged with kit/joint-68 (177a58ad2f, gh-52419767162): 654 unit tests and 13 steps pass, none unjudged.
  - The shipped dock (bbf244cd40, gh-52419566671): 67 lines pass. The window of an app that does not answer is moved by the keys and put back, and a screen reader is told; with the dock left untold that line alone is red.
  - Faults (gh-52419547996): five of eight red as named. Three were not, as the checks were too weak: the full-screen window covered the dock, the keys came faster than a person's, and one fault broke the step off early. The step is repaired (f873e3eb76), and those three run again in gh-52422103898.
- 2026-12-29T01:12Z Handed in for the 69th: kit/t2456-move-window f873e3eb76 on kit/joint-68 b9cecfbb20.
  - The last faults are red in the lines named for them (gh-52422103898), and the repaired step is clean there.
  - Not tried: a session that goes behind, Escape after the window went to another screen, a real mouse, keyboard and screen reader.
  - For the owner: the line's name, "Move Window", and the pointer that goes to the window. The translations are drafts.
- 2026-12-29T01:14Z Read by the coordinator and joined into the desktop's 68th build (branch head f873e3eb76), one build earlier than planned.
  - The task stays open for the owner: the line's name, "Move Window", and the pointer that goes to the window's top edge.
- 2026-12-29T01:19Z In kit/joint-68 (e6cd0a29d6). Three checks on top, on kit/t2456-checks for the 69th: Escape from another screen and another scale, what the system asks meanwhile, the step with OpenGL.
  - Changed with them: a surface of the shell that takes the keyboard now ends the move.
- 2026-12-29T01:40Z The three checks on top, on kit/t2456-checks: the first whole run (gh-52425282348) had 4 red lines with each renderer, all of them the step's own mistakes, none the desktop's.
  - It looked for the window past the edge of the first screen, where only its larger half was.
  - It took 'no scale told yet' for another scale than 1.
  - It counted a press as one button event; it is two, with its release.
  - Put right in 80fe15bb06 and started again, with both faults: gh-52426895545.
