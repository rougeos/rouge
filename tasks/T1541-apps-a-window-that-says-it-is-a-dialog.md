---
id: T1541
title: Apps: a window that says it is a dialog, and the system's dialogs above an app's window
status: done
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-26T20:39Z
parent: T664
---

## Goal

Every permission of an installed app gets the owner's word, one at a time (D184). The OS coordinator compared what the desktop offers a sandboxed app with what was ruled (T611, 2026-12-25), and found two small things without a ruling. Both came with the dialogs of T664 and work today.

- **A window says that it is a dialog** of another window of the same app (`xdg_wm_dialog_v1`). The desktop keeps it above that window. If it is one that has to be answered first, the window behind takes no press until it is.
- **An app hands out a reference to its window** (`zxdg_exporter_v2`), so that a dialog of the system's, Open or Save, stands above that window. A sandboxed app cannot use such a reference, only give out its own. It tells nothing about the window: no picture, size, place or title.

Nothing changes until the answer.

## Choice

May every installed app do these two small things with its windows? Both work today, but neither has your word yet, and your rule is that each permission gets it.

The first: an app says that one of its windows is a dialog. The desktop then keeps it above the window it belongs to, and if it has to be answered first, the window behind takes no clicks until it is. This only ever affects the app's own windows.

The second: an app lets the system put an Open or Save dialog above its window. For that it hands out a reference to the window. The reference tells nothing about the window, neither its picture nor its title, and a sandboxed app cannot use another app's.

I recommend yes to both. Without the first, a dialog of another maker's app can slip behind its own window. Without the second, an Open or Save dialog stands loose on the screen, tied to no window.

1. Yes to both
2. Only the first: an app's own dialogs
3. Only the second: Open and Save above its window
4. Neither for now

Lean: 1

## Answer

- 2026-12-26T12:22Z option 1: Yes to both

## Done when

- [x] The owner has said for each of the two whether every installed app may do it
- [x] The answer is a decision record, and the compositor's table and the OS list of what is offered say who ruled

## Log

- 2026-12-25T09:40Z asked: May every installed app do these two small things with its windows? Both work today, but neither has your word yet, and your rule is that each permission gets it. The first: an app says that one of its windows is a dialog. The desktop then keeps it above the window it belongs to, and if it has to be answered first, the window behind takes no clicks until it is. This only ever affects the app's own windows. The second: an app lets the system put an Open or Save dialog above its window. For that it hands out a reference to the window. The reference tells nothing about the window, neither its picture nor its title, and a sandboxed app cannot use another app's. I recommend yes to both. Without the first, a dialog of another maker's app can slip behind its own window. Without the second, an Open or Save dialog stands loose on the screen, tied to no window. (1: Yes to both; 2: Only the first: an app's own dialogs; 3: Only the second: Open and Save above its window; 4: Neither for now)
- 2026-12-26T12:22Z answered: option 1 (Yes to both)
- 2026-12-26T12:31Z The owner said yes to both, for every installed app (option 1, 2026-12-26). Nothing changes in the code: both work today. Left: the decision record, and who ruled in the compositor's table and in the base's list of what is offered.
- 2026-12-26T12:31Z started
- 2026-12-26T12:37Z checked: The owner has said for each of the two whether every installed app may do it
- 2026-12-26T12:37Z checked: The answer is a decision record, and the compositor's table and the OS list of what is offered say who ruled
- 2026-12-26T12:37Z unchecked: The answer is a decision record, and the compositor's table and the OS list of what is offered say who ruled
- 2026-12-26T12:37Z D246 is on main in 45681b2d8, and the compositor's table says who ruled. Left: the base system's list of what is offered still says that these two are open; its coordinator changes the two rows.
- 2026-12-26T18:17Z The base's two rows name D246 now, on its joint branch. This closes when that is on main.
- 2026-12-26T20:39Z checked: The answer is a decision record, and the compositor's table and the OS list of what is offered say who ruled
- 2026-12-26T20:39Z done

## Result

The owner's answer, yes to both, is D246: an app of another maker may say that a window is a dialog, and the system may put Open and Save above the app's window. The record, the compositor's table and the base's list of what is offered all name it (the list on main in 0fac40097).
