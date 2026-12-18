---
id: T177
title: Controls: an inventory of SwiftUI's standard and fancier controls against the library, for the owner to pick from
status: in-progress
owner: inventory agent
area: kit
created: 2026-12-18
updated: 2026-12-18T09:14Z
---

## Goal

The owner, 2026-12-18: "Do an inventory of standard SwiftUI controls, and tell me what we're missing. You can create a task that asks me which ones to implement of that. I think we could also from some 'fancier' SwiftUI-type controls, like the animated numbers (when counting down a time for example)." An inventory of SwiftUI's standard controls and views, each set against what the component library has today, so that the owner can pick what to build; and a second list of the fancier pieces SwiftUI gives (animated number changes, symbol effects, gauges and the like), each with what it would take in our framework.

## Done when

- [x] A document lists every standard SwiftUI control and container a desktop app uses (macOS first, iPad where it adds something), grouped, each with: what it is, whether we have it (the component's name), have it in part (what is missing), or lack it; and what building it would take (size, and whether the renderer already offers the piece)
- [x] A second list: the fancier SwiftUI pieces (numeric text transitions, symbol effects, content transitions, gauges, progress styles, matched geometry, phase and keyframe animation, haptic-like feedback, and others found), same columns, with how each would be written in our interface
- [x] A recommendation: which to build first and why, in a few groups the owner can say yes or no to
- [ ] The question put to the owner in the inbox with those groups as options; their answer turned into tasks

## Log

- 2026-12-18T09:04Z started
- 2026-12-18T09:04Z assigned: inventory agent
- 2026-12-18T09:05Z Started: read the library's exports, inventory.md, components.md, gaps.md; Apple's SwiftUI topic pages being swept in parallel.
- 2026-12-18T09:06Z Read our side: 30 exports in packages/components, the prototypes' own pieces (Files path and status bars, Messages bubbles and compose, Tasks' sectioned list and option rows, Desktop dock and taskbar), the core's style and motion (springs, tweens, enter and exit presets, loops, matched, bindings, blur, linear gradients, tabular figures) and, in the renderer, what the core does not expose yet (a roll transition, keyframes, stagger, radial gradients, effect layers).
- 2026-12-18T09:10Z Apple's SwiftUI topic pages swept (SDK 27.3: controls, menus, lists, tables, navigation, modal presentations, toolbars, search, text, layout, scroll views, images, drawing, documents, styles, animations, Symbols effects, sensory feedback). Apple documents numericText's purpose and its need for an animation, not its look (per-digit offset and blur are observed behaviour, not documented). Writing the document.
- 2026-12-18T09:14Z Document written: kit/docs/proposals/controls-inventory.md (row in kit/docs/README.md), commit 6f26b0ac on kit/t177, pushed (docs only, no workflow run). Part 1: 121 standard controls, HAVE 25, PART 29, MISSING 67. Part 2: 38 fancier pieces; building block in the core for 19, in the renderer only for 9, neither for 10. Part 3: six groups and the question for the owner, ready for the inbox. Not asked; no build tasks created.
- 2026-12-18T09:14Z checked: A document lists every standard SwiftUI control and container a desktop app uses (macOS first, iPad where it adds something), grouped, each with: what it is, whether we have it (the component's name), have it in part (what is missing), or lack it; and what building it would take (size, and whether the renderer already offers the piece)
- 2026-12-18T09:14Z checked: A second list: the fancier SwiftUI pieces (numeric text transitions, symbol effects, content transitions, gauges, progress styles, matched geometry, phase and keyframe animation, haptic-like feedback, and others found), same columns, with how each would be written in our interface
- 2026-12-18T09:14Z checked: A recommendation: which to build first and why, in a few groups the owner can say yes or no to
