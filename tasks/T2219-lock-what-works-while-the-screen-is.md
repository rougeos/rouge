---
id: T2219
title: Lock: what works while the screen is locked
status: in-progress
owner: t2219-lock-works
area: kit
created: 2026-12-27
updated: 2026-12-28T14:40Z
parent: T1276
---

## Goal

Step 7 of the design page (section 8): what a person can do at a locked screen without the password. The volume and brightness keys with their pill, Play and Pause, a look at the battery, joining a network that the computer knows, and the power menu.

It needs the lock program first.

## Done when

- [ ] Each row of the page's table "While locked" has a line in the check: volume, brightness, media keys with their pill, battery, network, keyboard layout, sleep, restart, shut down
- [ ] Nothing of the session is shown: no notification, no title of the music, no name of an app
- [ ] Restart and Shut Down go by the leave service; Sign Out is not offered

## Log

- 2026-12-27T22:47Z First question for this task, from T2218: which key goes from the password's field to the bar without costing the password anything?
  - A menu that opens only by a pointer shuts out a person who has none. T2218 builds no menu in the program, so nothing is lost before this task.
- 2026-12-28T14:33Z assigned: t2219-lock-works
- 2026-12-28T14:34Z started
- 2026-12-28T14:38Z Plan, before anything is built. What the page's table "While locked" asks, and what is there today.
  - Volume, brightness, keyboard light, media keys: they act today. The compositor keeps them from every app and tells the desktop's program, locked or not. Missing: the pill on the locked screen, and any check of it.
  - Battery, network, keyboard layout: the locked screen's bar shows them as signs (T2218), the network without its name. They open nothing.
  - Sleep, Restart, Shut Down: not there. The parts are: the leave service, and the system menu's way to it.
  - Joining a network that the computer knows: not there.
  - Notifications, title of the music, names of apps: nothing of them reaches the locked screen's program today. No check says so yet.
  - Order, each piece landing alone:
  - 1. The keys with their pill. The desktop's program stays the only one that acts. What its bar would show (volume, brightness or keyboard light, how far, muted) it also says to the compositor, which passes it to the locked screen's program: only while locked and not at rest, and only right after such a key that the compositor itself saw. So a volume that an app changes shows nothing.
  - 2. The bar's items can be reached and open a small menu: battery and network, no name in it. On top of T2223's battery source.
  - 3. Sleep, Restart, Shut Down through the leave service. Sign Out is not offered. What a locked screen can start is one list in the compositor.
  - 4. Joining a known network, from the same list.
  - 5. The keyboard layout's menu.
  - With the locked screen's program dead or hanging: the keys act without a pill, the cover stands, the password opens. Each piece has a line for that.
  - Checks: one line for each row of the table, each seen to fail once.
- 2026-12-28T14:38Z Kit coordinator decided: Tab leads from the password's field to the bar and Shift+Tab back; the first character typed in the bar goes to the field, and the person is in the field again, so the next Return sends the password.
- 2026-12-28T14:40Z Decided by the Kit coordinator, for piece 2 (the first question above): Tab goes from the field to the bar, Shift+Tab back.
  - The first character typed in the bar takes the person back to the field and is typed there, so the Return after it sends the password. Return acts on an item only while nothing was typed since the Tab. Escape goes to the field and does not empty it.
  - It gets its own check: Tab, a letter, Return sends the password and opens nothing.
  - Piece 1 is being built as planned.
