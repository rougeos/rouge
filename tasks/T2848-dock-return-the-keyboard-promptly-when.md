---
id: T2848
title: Dock — Return the keyboard promptly when Open Folder fails
status: in-progress
owner: t2848-open-fails
area: kit
created: 2026-12-31
updated: 2026-12-31T02:32Z
parent: T2760
---

## Goal

When the dock cannot open a folder, return the keyboard to the window the person was using as soon as the refusal is known. Respect a later choice of window.
On x86_64 TEST image 33, open Home in Files. With Downloads unreadable, click Downloads in the dock. Its card reports “This folder cannot be read”. Press Open Folder.
The card closed within 0.25 seconds. The dock had reported fileUnreadable by 1.57 seconds, but the only window was still inactive and unfocused at 4.62 seconds. Home had focus again at 6.55 seconds, before access was restored. Run 52884300267, steps 11 to 12b.

## Done when

- [ ] After a dock folder request fails, the previous window can receive keyboard input promptly without another click. A later choice of window keeps the keyboard.
- [ ] Check the refusal and an ordinary successful open. Tell Apps which desktop build to check.

## Log

- 2026-12-31T02:21Z The cause, read in the code: while something opens, no window has the keyboard, for up to 5 seconds from the press, so that what is typed does not go to the wrong window
  - the dock knows after 1.6 seconds that it failed, but has no way to say so; only the launcher has one, for an app that did not open
  - the repair: the piece of the desktop that started it says that nothing comes, and the keyboard goes back at once, unless the person has gone elsewhere since. The same for an app that does not start from the dock
  - for Build 84
- 2026-12-31T02:28Z started: The repair starts on kit/t2848-open-fails, over the 83rd build
- 2026-12-31T02:32Z A compositor check that shows the fault is written and running on a hosted runner. The repair is pushed: the dock says at a press that it starts something, and later that nothing came; the compositor then ends the wait of that press only. Dock tests pass on the Mac; compositor checks to come.
