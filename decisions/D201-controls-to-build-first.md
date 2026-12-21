---
id: D201
title: Which controls the library gains first, from the inventory against SwiftUI
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D214]
refines: []
specs:
  - specs/13-app-framework.md
  - specs/kit-plan.md
---

# D201: Which controls the library gains first, from the inventory against SwiftUI

The component library gains, of the six groups of the inventory: the form controls a settings app needs, together with a standard settings panel and a standard about panel; the pickers for dates and colors; and data display, lists and search. Of the lively pieces, only the animated number. Navigation and presentation are standardized after they feel right in our own apps, and system views wait.

**Status:** decided on 2026-12-21 by the owner, in answer to task T177. Nothing of it is built yet; each part is a task.

## Context

The owner asked for an inventory of SwiftUI's standard controls against our library, and named the livelier pieces as well ("like the animated numbers (when counting down a time for example)"). The inventory (`kit/docs/proposals/controls-inventory.md`, 2026-12-18) counted 121 standard controls, of which the library had 25, had 29 in part and lacked 67, and 38 livelier pieces. It grouped what is missing into six groups with rough sizes in agent-days, and asked which to build, and in what order.

## Options considered

The six groups, any number of them, in the owner's order:

1. Form controls a settings app needs: form layouts, labeled content, group box, disclosure group, stepper, number field, the full alert (about 24 days).
2. Pickers for dates and colors (about 22 days).
3. Navigation and presentation: split views with a draggable divider, inspector, tabs, sheets, commands (about 53 days).
4. Data display, lists and search: progress and spinners, empty states, table and outline completion, grids, token field, search suggestions (about 75 days).
5. Lively pieces, the animated number first: symbol effects, gauges, timers, matched geometry, shimmer, swipe actions (about 56 days), which would allow those motions as exceptions to the motion rules.
6. System views and services: charts, map, photos picker, video player, web view, share, file panels (98 days and more).

And two short answers: only the animated number now, or none for now.

## The decision, in the owner's words

"1. Yes. We'll also need standard ways to lay out settings panel, like iOS/macOS have, so that apps can easily have a 'standard' looking settings panel. Same for an about panel. 2. Yes. 3. We've already kind of started on this with the files/tasks/messages apps. We'll stardardize once it feels good in apps. But yes, we'll need more. Make suggestions for the core components we'll need for our initial list of apps. 4. Yes. 5. Let's start with just the animated numbers. 6. Can wait for now. Once we have the files app going we'll build the file/folder dialogs."

So:

- **Group 1: yes**, and two things the inventory did not list: a standard layout for an app's settings panel, and one for its about panel, so that every app's looks the same without each app designing it.
- **Group 2: yes.**
- **Group 3: not as a group now.** The prototype apps (Files, Tasks, Messages) have begun these pieces by hand; they become library components once they feel right there. Asked for meanwhile: suggestions for the core components our initial list of apps needs.
- **Group 4: yes.**
- **Group 5: the animated number only.** The other lively pieces, and the exceptions to the motion rules they would need, are not agreed.
- **Group 6: waits.** The file and folder dialogs are built once the Files app is under way.

## Why

The owner gave the reasons above and no others. For group 3 the reason is stated: the pieces are standardized from what feels good in real apps, not designed ahead of them. No reason was given for the choice among the other groups; the inventory's own argument for groups 1, 2 and 4 was that Settings, Mail and Calendar, and Files need them first.

No order among groups 1, 2 and 4 was given. The coordinator's order, which is a plan and not part of the decision: the animated number (small), then group 1 with the two panels (Settings is built into the OS image and is the first app that needs them), then group 4, then group 2.

## Costs and consequences accepted

- About 120 agent-days of components by the inventory's rough sizes, before the two panels.
- Until group 3 is standardized, each app composes its split views, inspectors and sheets by hand, and they may differ between apps.
- No charts, map, video or web views as library components for now; an app that needs one waits or builds its own.

## Links

- `kit/docs/proposals/controls-inventory.md`: the inventory, its groups and sizes.
- `specs/kit-plan.md`: where these sit in the order of the desktop's work.
- Tasks T177 (the inventory and the question), T279 (forms and the two panels), T280 (pickers), T281 (the suggestions for our first apps), T282 (data display, lists and search), T283 (the animated number).
