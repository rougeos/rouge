---
id: T177
title: Controls: an inventory of SwiftUI's standard and fancier controls against the library, for the owner to pick from
status: done
owner: inventory agent
area: kit
created: 2026-12-18
updated: 2026-12-21T02:44Z
---

## Goal

The owner, 2026-12-18: "Do an inventory of standard SwiftUI controls, and tell me what we're missing. You can create a task that asks me which ones to implement of that.

I think we could also from some 'fancier' SwiftUI-type controls, like the animated numbers (when counting down a time for example)."

An inventory of SwiftUI's standard controls and views, each set against what the component library has today, so that the owner can pick what to build;

and a second list of the fancier pieces SwiftUI gives (animated number changes, symbol effects, gauges and the like), each with what it would take in our framework.

## Choice

Which of these groups of controls should we build, and in what order?
The inventory is kit/docs/proposals/controls-inventory.md (121 standard SwiftUI controls: we have 25, have 29 in part, lack 67; and 38 livelier pieces).
Each group's items and sizes are in its Part 3.
Pick any number, in your order; sizes are agent-days and rough.

1. 1. Form controls a settings app needs: form layouts, labeled content, group box, disclosure group, stepper, number field, the full alert (about 24 days; Settings first)
2. 2. Pickers for dates and colors (about 22 days; Mail and Calendar first)
3. 3. Navigation and presentation: split views with a draggable divider, inspector, tabs, sheets, commands (about 53 days; Files and the browser first)
4. 4. Data display, lists and search: progress and spinners, empty states, table and outline completion, grids, token field, search suggestions (about 75 days; Files and Mail first)
5. 5. Lively pieces, the animated number first: symbol effects, gauges, timers, matched geometry, shimmer, swipe actions (about 56 days; a yes allows these motions as exceptions to the motion rules)
6. 6. System views and services, later: charts, map, photos picker, video player, web view, share, file panels (98 days and more; each needs design)
7. Only the animated number now, the rest later
8. None for now

## Answer

- 2026-12-21T02:40Z wrote: 1. Yes. We'll also need standard ways to lay out settings panel, like iOS/macOS have, so that apps can easily have a 'standard' looking settings panel. Same for an about panel. 2. Yes. 3. We've already kind of started on this with the files/tasks/messages apps. We'll stardardize once it feels good in apps. But yes, we'll need more. Make suggestions for the core components we'll need for our initial list of apps. 4. Yes. 5. Let's start with just the animated numbers. 6. Can wait for now. Once we have the files app going we'll build the file/folder dialogs.

## Done when

- [x] A document lists every standard SwiftUI control and container a desktop app uses (macOS first, iPad where it adds something), grouped, each with: what it is, whether we have it (the component's name), have it in part (what is missing), or lack it;
  - and what building it would take (size, and whether the renderer already offers the piece)
- [x] A second list: the fancier SwiftUI pieces (numeric text transitions, symbol effects, content transitions, gauges, progress styles, matched geometry, phase and keyframe animation, haptic-like feedback, and others found), same columns, with how each would be written in our interface
- [x] A recommendation: which to build first and why, in a few groups the owner can say yes or no to
- [x] The question put to the owner in the inbox with those groups as options; their answer turned into tasks

## Log

- 2026-12-18T09:04Z started
- 2026-12-18T09:04Z assigned: inventory agent
- 2026-12-18T09:05Z Started: read the library's exports, inventory.md, components.md, gaps.md; Apple's SwiftUI topic pages being swept in parallel.
- 2026-12-18T09:06Z Read our side:
  - 30 exports in packages/components,
  - the prototypes' own pieces (Files path and status bars, Messages bubbles and compose, Tasks' sectioned list and option rows, Desktop dock and taskbar),
  - the core's style and motion (springs, tweens, enter and exit presets, loops, matched, bindings, blur, linear gradients, tabular figures) and,
  - in the renderer,
  - what the core does not expose yet (a roll transition, keyframes, stagger, radial gradients, effect layers).
- 2026-12-18T09:10Z Apple's SwiftUI topic pages swept (SDK 27.3: controls, menus, lists, tables, navigation, modal presentations, toolbars, search, text, layout, scroll views, images, drawing, documents, styles, animations, Symbols effects, sensory feedback).
  - Apple documents numericText's purpose and its need for an animation, not its look (per-digit offset and blur are observed behaviour, not documented). Writing the document.
- 2026-12-18T09:14Z Document written: kit/docs/proposals/controls-inventory.md (row in kit/docs/README.md), commit 6f26b0ac on kit/t177, pushed (docs only, no workflow run).
  - Part 1: 121 standard controls, HAVE 25, PART 29, MISSING 67. Part 2: 38 fancier pieces;
  - building block in the core for 19, in the renderer only for 9, neither for 10. Part 3: six groups and the question for the owner, ready for the inbox. Not asked; no build tasks created.
- 2026-12-18T09:14Z checked: A document lists every standard SwiftUI control and container a desktop app uses (macOS first, iPad where it adds something), grouped, each with: what it is, whether we have it (the component's name), have it in part (what is missing), or lack it;
  - and what building it would take (size, and whether the renderer already offers the piece)
- 2026-12-18T09:14Z checked: A second list: the fancier SwiftUI pieces (numeric text transitions, symbol effects, content transitions, gauges, progress styles, matched geometry, phase and keyframe animation, haptic-like feedback, and others found), same columns, with how each would be written in our interface
- 2026-12-18T09:14Z checked: A recommendation: which to build first and why, in a few groups the owner can say yes or no to
- 2026-12-18T09:15Z The inventory landed on main (a106d8f7, docs only): kit/docs/proposals/controls-inventory.md. 121 standard controls: 25 had, 29 in part, 67 missing; 38 livelier pieces.
  - Read by the coordinator (sections, the six groups, the animated number's sketch).
  - Found wrong in our own files while reading, to fix with the canvas cleanup or the next docs pass: the design inventory lists the text link and the menu bar as not built and has no row for joined buttons;
  - the components README leaves out joined buttons and the menu bar; our spring-snappy and spring-bouncy share SwiftUI's preset names but not its values;
  - the core refuses linear curves and delays, which a timer's progress bar and staggered motion need.
- 2026-12-18T09:15Z asked: Which of these groups of controls should we build, and in what order?
  - The inventory is kit/docs/proposals/controls-inventory.md (121 standard SwiftUI controls: we have 25, have 29 in part, lack 67; and 38 livelier pieces).
  - Each group's items and sizes are in its Part 3. Pick any number, in your order; sizes are agent-days and rough.
  - (1: 1. Form controls a settings app needs: form layouts, labeled content, group box, disclosure group, stepper, number field, the full alert (about 24 days; Settings first);
  - 2: 2. Pickers for dates and colors (about 22 days; Mail and Calendar first);
  - 3: 3. Navigation and presentation: split views with a draggable divider, inspector, tabs, sheets, commands (about 53 days; Files and the browser first);
  - 4: 4. Data display, lists and search: progress and spinners, empty states, table and outline completion, grids, token field, search suggestions (about 75 days; Files and Mail first);
  - 5: 5. Lively pieces, the animated number first: symbol effects, gauges, timers, matched geometry, shimmer, swipe actions (about 56 days; a yes allows these motions as exceptions to the motion rules);
  - 6: 6. System views and services, later: charts, map, photos picker, video player, web view, share, file panels (98 days and more; each needs design);
  - 7: Only the animated number now, the rest later;
  - 8: None for now)
- 2026-12-21T02:07Z reworded: Which of these groups of controls should we build, and in what order?
  - The inventory is kit/docs/proposals/controls-inventory.md (121 standard SwiftUI controls: we have 25, have 29 in part, lack 67; and 38 livelier pieces).
  - Each group's items and sizes are in its Part 3. Pick any number, in your order; sizes are agent-days and rough.
  - (1: 1. Form controls a settings app needs: form layouts, labeled content, group box, disclosure group, stepper, number field, the full alert (about 24 days; Settings first);
  - 2: 2. Pickers for dates and colors (about 22 days; Mail and Calendar first);
  - 3: 3. Navigation and presentation: split views with a draggable divider, inspector, tabs, sheets, commands (about 53 days; Files and the browser first);
  - 4: 4. Data display, lists and search: progress and spinners, empty states, table and outline completion, grids, token field, search suggestions (about 75 days; Files and Mail first);
  - 5: 5. Lively pieces, the animated number first: symbol effects, gauges, timers, matched geometry, shimmer, swipe actions (about 56 days; a yes allows these motions as exceptions to the motion rules);
  - 6: 6. System views and services, later: charts, map, photos picker, video player, web view, share, file panels (98 days and more; each needs design);
  - 7: Only the animated number now, the rest later;
  - 8: None for now)
- 2026-12-21T02:40Z answered: 1. Yes. We'll also need standard ways to lay out settings panel, like iOS/macOS have, so that apps can easily have a 'standard' looking settings panel. Same for an about panel.
  - 2. Yes. 3. We've already kind of started on this with the files/tasks/messages apps. We'll stardardize once it feels good in apps.
  - But yes, we'll need more. Make suggestions for the core components we'll need for our initial list of apps.
  - 4. Yes. 5. Let's start with just the animated numbers. 6. Can wait for now.
  - Once we have the files app going we'll build the file/folder dialogs.
- 2026-12-21T02:44Z checked: The question put to the owner in the inbox with those groups as options; their answer turned into tasks
- 2026-12-21T02:44Z done

## Result

The owner's answer recorded as D201 and turned into tasks:
- the animated number (T283),
- forms with the standard settings and about panels (T279),
- data display, lists and search (T282),
- pickers for dates and colors (T280),
- and suggestions for the core navigation components our first apps need (T281).

System views wait; the file and folder dialogs come with the Files app.
