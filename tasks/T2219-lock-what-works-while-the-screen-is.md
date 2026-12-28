---
id: T2219
title: Lock: what works while the screen is locked
status: in-progress
owner: t2219-lock-works
area: kit
created: 2026-12-27
updated: 2026-12-28T17:35Z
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
- 2026-12-28T14:46Z Piece 1 is written, on the branch kit/t2219-lock-works (626c7c3ce). Two hosted jobs run: the compositor's checks (gh-52318550674) and the framework's (gh-52318582776).
  - The desktop's program says how a level stands only while the compositor asks for it, which is behind the lock. The compositor passes it on after a key for that level alone.
  - The pill is one component now, which the bar and the locked screen both draw.
  - On the Mac: types, and the plain tests of the feed, the lock's line and the component rules pass.
- 2026-12-28T15:01Z The framework's side of piece 1 passes (gh-52318582776): types, the plain tests, the parts lock 19, menubar 62, and shell-feed, desktop-program and shell-menus 69 lines, none failed.
  - The pill was looked at in the pictures of the real program on our compositor: the bar's own shape, above the time.
  - The compositor's checks still run (gh-52318550674). The planted faults of the framework's side run (gh-52321223406).
- 2026-12-28T15:17Z The compositor's side of piece 1 passes (gh-52318550674): 557 unit tests, clippy, the new step lock_levels with 18 lines, and 14 steps beside it with 1103 lines, none failed.
  - Eight planted faults, each seen by the line meant for it (gh-52321538362): a level passed on at any time, at rest, under the cover; not asked for while locked, asked for while open; the keys lost behind the lock; a level over the whole; the key's name told to the locked screen.
  - Found on the way by the agent of T2398: at the sign-in screen Escape three times left the plain cover for good. Repaired in a commit of its own (4f49c26b9), its check runs (gh-52323027609).
- 2026-12-28T15:58Z Piece 1 is proven, at c835e025e on kit/t2219-lock-works.
  - Seven planted faults of the framework's side are each seen by the line meant for it. Two were not at first: the check of the pill that nobody sees looked too late. It now looks while the pill would still be there (gh-52321223406, gh-52327005217, with 5 clean runs of the part lock, 19 lines each).
  - The repair at the sign-in screen is proven too: Escape three times puts the program aside until a sleep or a change of session, and both lines fail without it (gh-52324976105).
  - The parts a change of the compositor needs ran once (gh-52321549590). One line is red, launcher.right-at-another-scale, which T2396 has. Six lines of the prototypes' motion were not judged on the hosted machine.
- 2026-12-28T16:00Z Decided by the Kit coordinator (15:59Z), for Restart and Shut Down behind the lock. The desktop's program does it, on the compositor's word, with the same checks of the press as the rest.
  - The locked screen asks once before anything is closed: "Restart? Open apps will be closed.", with Restart and Cancel. Escape, and 10 s without a key, are Cancel.
  - Work under way by an app's own line: nothing is closed, and the screen says that apps have unsaved work and to unlock first. No count, no name.
  - Else the windows are asked to close. If one is still there after 5 s the order is taken back, and the sentence also says that some apps may have been closed.
  - Others signed in, a line of the system's, or a failure: a sentence without names, and nothing happens.
  - Piece 1 is with the outside readers. The sign-in screen's repair is in the 64th by itself.
  - Next: the compositor's half of piece 2, Tab from the field to the bar.
- 2026-12-28T16:07Z Both readings of piece 1 are received and judged; one round of repairs.
- 2026-12-28T16:27Z Piece 1's round of repairs is on kit/t2219-levels, a branch without piece 2, so that it can be joined by itself. Its jobs run: the compositor's steps, the faults, and the framework's parts.
- 2026-12-28T17:26Z Piece 1's branch has main in it (84115adaa). The pill now and then comes a second late: with the kept drawing programs removed it is drawn 1.29 s after the key in five starts of six, with them kept 0.29 s in six of six (gh-52344639475).
  - The processor time of the program is the same both ways, so it waits for something and does not compile for that second. What it waits for is being read from what it and the compositor say to each other.
  - The kit half of the bar's menu and of the leaving is on its own branch; a menu there now sees an arrow and Return that come in one go.
- 2026-12-28T17:35Z The late pill is explained, and the last entry was wrong about it: the program does compile in that second. Its own lines show one frame of 1.55 s, the first with the pill's blurred content, and none like it with the kept programs there (gh-52347293430).
  - That is T577, which the bar's own pill has too: the graphics driver makes the blur's programs at their first use. With a graphics card it is less than a tenth of a second.
  - The check now tells it apart: a pill during which the driver kept new programs, and that was never whole, is said as known, and the next one is judged. Any other missing pill is red as before.
