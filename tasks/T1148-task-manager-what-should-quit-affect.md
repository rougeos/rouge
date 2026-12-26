---
id: T1148
title: Task Manager — What should Quit affect when an app runs twice?
status: done
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T12:35Z
parent: T506
---

## Goal

Owner, 2026-12-24 UTC, in T506

“Also, let’s add buttons to terminate.”

One row combines the CPU and memory use of all running copies of an app for this account. D523 makes these readings read-only. Decide which running copies the desktop should let the person quit through Task Manager.

The buttons can be tried with samples in T506 while this question is open.

## Choice

Suppose two copies of an app are running. Task Manager currently shows one row with their combined CPU and memory use. What should Quit and Force Quit affect?

I recommend keeping one row and letting you expand it to choose a single copy. The combined row would clearly say “Quit Both” or show the count. This gives you a way to stop one stuck copy while keeping work in the other.

Quit would let the app handle unsaved work. Force Quit would warn before stopping the selected copies. The desktop would limit both actions to your account and leave any newly started copy alone.

1. Allow both, with an expandable row for individual copies
2. Always act on all copies in the row and show the count
3. Show each running copy separately and act on one at a time

Lean: 1

## Answer

- 2026-12-26T11:54Z option 1: Allow both, with an expandable row for individual copies

## Done when

- [x] Settle the scope of Quit and Force Quit in Q503. Keep control limited to the current account and independent of display names.
- [x] Record the decision and agree on the desktop integration with Kit before enabling real actions.

## Log

- 2026-12-24T01:17Z started: A reading can cover more than one launch. The desktop will need to identify the intended running copies separately from their shared name.
- 2026-12-24T01:17Z asked: Suppose two copies of an app are running. Task Manager currently shows one row with their combined CPU and memory use. What should Quit and Force Quit affect? I recommend keeping one row and letting you expand it to choose a single copy. The combined row would clearly say “Quit Both” or show the count. This gives you a way to stop one stuck copy while keeping work in the other. Quit would let the app handle unsaved work. Force Quit would warn before stopping the selected copies. The desktop would limit both actions to your account and leave any newly started copy alone. (1: Allow both, with an expandable row for individual copies; 2: Always act on all copies in the row and show the count; 3: Show each running copy separately and act on one at a time)
- 2026-12-26T11:54Z answered: option 1 (Allow both, with an expandable row for individual copies)
- 2026-12-26T12:31Z T1151 already requires exact launch identifiers, a recheck on handoff and Kit’s T662 actions. Sent the owner’s choice of both group and single-copy actions to Kit. The controls remain a preview until the desktop supports them.
- 2026-12-26T12:34Z D541 keeps both scopes in one expandable row. Kit confirmed T1151 will use the shared desktop path in T662. Keep the current account and recheck original launches before the action.
- 2026-12-26T12:35Z checked: Settle the scope of Quit and Force Quit in Q503. Keep control limited to the current account and independent of display names.
- 2026-12-26T12:35Z checked: Record the decision and agree on the desktop integration with Kit before enabling real actions.
- 2026-12-26T12:35Z done

## Result

D541 allows Quit and Force Quit for one copy or the displayed group. Kit agreed on the launch checks in T1151. The desktop must provide them before the actions go live.
