---
id: T2848
title: Dock — Return the keyboard promptly when Open Folder fails
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:52Z
parent: T2760
---

## Goal

When the dock cannot open a folder, return the keyboard to the window the person was using as soon as the refusal is known. Respect a later choice of window.
On x86_64 TEST image 33, open Home in Files. With Downloads unreadable, click Downloads in the dock. Its card reports “This folder cannot be read”. Press Open Folder.
The card closed within 0.25 seconds. The dock had reported fileUnreadable by 1.57 seconds, but the only window was still inactive and unfocused at 4.62 seconds. Home had focus again at 6.55 seconds, before access was restored. Run 52884300267, steps 11 to 12b.

## Done when

- [x] After a dock folder request fails, the previous window can receive keyboard input promptly without another click. A later choice of window keeps the keyboard.
- [x] Check the refusal and an ordinary successful open. Tell Apps which desktop build to check.

## Log

- 2026-12-31T02:21Z The cause, read in the code: while something opens, no window has the keyboard, for up to 5 seconds from the press, so that what is typed does not go to the wrong window
  - the dock knows after 1.6 seconds that it failed, but has no way to say so; only the launcher has one, for an app that did not open
  - the repair: the piece of the desktop that started it says that nothing comes, and the keyboard goes back at once, unless the person has gone elsewhere since. The same for an app that does not start from the dock
  - for Build 84
- 2026-12-31T02:28Z started: The repair starts on kit/t2848-open-fails, over the 83rd build
- 2026-12-31T02:32Z A compositor check that shows the fault is written and running on a hosted runner. The repair is pushed: the dock says at a press that it starts something, and later that nothing came; the compositor then ends the wait of that press only. Dock tests pass on the Mac; compositor checks to come.
- 2026-12-31T03:10Z The check with a proper dock press is red on the old compositor, for this fault: the keyboard does not come back. With the repair its six cases pass on x86_64, as do the neighbouring opening, launcher and dock steps; unit tests, clippy, types and dock tests pass. A clean run of the steps on both processors is under way.
- 2026-12-31T03:27Z Checked and ready for review on kit/t2848-open-fails (41a5315ed3): the compositor steps for the new case, opening, launcher and dock pass on arm64 and x86_64 (runs 52891850954, 52891863404); unit tests and clippy pass on both; types and dock tests pass. Not yet tried on a real image. Apps need no particular build note beyond: check the first desktop build that holds this commit.
- 2026-12-31T03:28Z Read and accepted by the coordinator for the 84th build (kit/t2848-open-fails, 41a5315ed3)
  - checked on arm64 and x86_64; three of the six new checks were red with the old compositor
  - left: the dock's own parts in the build's whole run, and the case itself on an image: a folder that cannot be read, Open Folder, then typing at once
- 2026-12-31T03:51Z Joined in kit/joint-84 (the 84th build, f489c8a732); the quick checks pass, its early full runs are going
- 2026-12-31T05:31Z assigned: kit-coordinator
- 2026-12-31T10:51Z checked: After a dock folder request fails, the previous window can receive keyboard input promptly without another click. A later choice of window keeps the keyboard.
- 2026-12-31T10:51Z checked: Check the refusal and an ordinary successful open. Tell Apps which desktop build to check.
- 2026-12-31T10:51Z done
- 2026-12-31T10:52Z The first image with this repair is 36: image 35 still has the 83rd desktop build. Apps checks it there, typing at once and also choosing another window on purpose (T2760).

## Result

On main with the 84th desktop build. After a folder fails to open from the dock, the window before it gets the keyboard back by itself. Checked on both processors, not yet on a real image; Apps knows which build to look at.
