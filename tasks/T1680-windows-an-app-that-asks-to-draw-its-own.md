---
id: T1680
title: Windows: an app that asks to draw its own title bar and draws none
status: in-progress
owner: t2395-grid-frame
area: kit
created: 2026-12-26
updated: 2026-12-29T01:39Z
---

## Goal

An app of another maker, seen on the test machine on 2026-12-26, tells the desktop that it draws its own title bar and then draws none. Its window has no bar and no buttons at all.

The owner, 2026-12, on title bars drawn by the desktop: "Decision: yes, support server side decorators. And we will need an option for apps that don't support it so that they can't get stuck."

Most apps that say this do draw something, so our frame around all of them would give two title bars. The compositor cannot see from the outside whether an app drew one.

Ways to look at: a command in the menu bar's window menu that puts our frame around this app's windows and is remembered; a list of apps that are known to draw none; the frame for every app of a kind that has no buttons of its own.

## Done when

- [x] What a person can do today with such a window is written down from a trial: move it, close it, minimize it, by the keys and from the menu bar
- [ ] The owner has chosen between the ways that remain, with a preview
- [ ] A window that draws nothing of its own can always be moved and closed with the pointer alone, shown by a check with a small client

## Log

- 2026-12-29T01:14Z assigned: t2395-grid-frame
- 2026-12-29T01:19Z started
- 2026-12-29T01:21Z The trial runs on a hosted machine (gh id in the next entry): the desktop as it ships, a small client that says it draws its own title bar and draws none, and beside it the same client with our frame.
  - Each way is tried on both: the pointer alone, the dock's menu, the menu bar, the keys, full screen, and an app that has stopped.
- 2026-12-29T01:32Z What a person can do today, tried on the desktop as it ships (gh-52424469666, at 71767c7603). The client says that it draws its own title bar and draws none; beside it ran the same client with our frame.
  - Move, by the pointer alone: only with Move Window in the dock's menu. A drag from its middle, its top or just over it does nothing.
  - Close, by the pointer alone: nothing does it. The dock's menu has its windows, Move Window and Keep in Dock; the app's name in the menu bar opens nothing.
  - Close, by the keys: Alt-F4, and only for a person who has chosen Control for shortcuts. Command-W and Command-Q go to the app, which may do nothing with them.
  - Minimize: Command-M. Nothing by the pointer. A press on its app in the dock brings it back.
  - Make larger: nothing, by the pointer or the keys. Its edges do not resize it and show the ordinary pointer.
  - Full screen: only its app can put it there or take it out. Escape, Control-Command-F, Command-M and Command-Option-Escape do not. It is the same for a window with our frame.
  - Its app has stopped answering: a drag from anywhere in it moves it, and the dock's menu has Move Window and Force Quit.
  - With our frame, the bar moves it, the edges resize it, and minimize and zoom work by their buttons. The close button was not pressed in this trial.
- 2026-12-29T01:32Z checked: What a person can do today with such a window is written down from a trial: move it, close it, minimize it, by the keys and from the menu bar
- 2026-12-29T01:34Z The coordinator's decision on the trial and the proposal, for the desktop's 69th build.
  - Quit in the dock's menu (T2501) is what always closes such a window with the pointer alone. No line "Close Window" beside it.
  - An app that takes part in the protocol for frames and asks for nothing in particular gets the desktop's frame, as docs/window-frames.md says. The code does not do that today.
  - Some twelve real apps are looked at next: what each asks for, and whether it draws a bar.
  - Giving the desktop's frame to one app, as a remembered choice, waits for that table and for the owner.
- 2026-12-29T01:39Z Decided by the coordinator: no line 'Close Window'. Quit in the dock's menu (T2501) is the way to close such a window by the pointer alone, and its check has this window too.
  - To repair now: an app that makes the protocol's object and names no mode, or takes its word back, gets our frame, as docs/window-frames.md, section 2, has it. The code told it to draw its own.
  - Nobody chose that: the rule is from the compositor's first stage, when there was no frame to give, and its reason was that our own apps draw theirs. They say so themselves, at once with the object, so nothing changes for them.
  - On kit/t1680-frame (6970d93420), with a check. It runs in gh-52426519674.
  - A survey of some twenty-five real apps runs beside it: what each asks for, and what it draws.
