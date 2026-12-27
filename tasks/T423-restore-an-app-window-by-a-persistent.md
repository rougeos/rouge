---
id: T423
title: Restore an app window by a persistent key across relaunches
status: queued
owner: kit coordinator
area: kit
created: 2026-12-22
updated: 2026-12-26T12:35Z
parent: T112
---

## Goal

Files and Messages need the desktop to match each restored window to its own screen and layout, even if two windows reopen in reverse order. The app keeps a stable key and its working state in SQLite.

Design the framework and desktop handoff with T112 and T122. Review the principles and the restart protocol with the owner before implementing. See Apps T412.

## Choice

You close a window, and an hour later you open that app again. Should its window come back where it was on the screen?

It is built that way since today's build, for every app of ours that has one window: it comes back at its place, with its size. It follows my recommendation and can still be changed.

Files does not do it yet. When you close its last window and open Files again, that window counts as a new one and is placed like one. With a yes, Files' first window takes the place of the one you closed last. A second window beside it stays a new one.

On a Mac, most windows come back where they were. If the display is gone, the window opens where you can reach it, and the old place is kept for when the display returns.

Either way, what was open at a restart comes back as it was, as you decided before.

1. Yes, always back where it was
2. Only after a restart; otherwise like a new window
3. Not yet: I will say more in the thread

Lean: 1

## Answer

- 2026-12-26T09:44Z option 1: Yes, always back where it was; Unless the app explicitly requests a special positioning. But yes, always in a place where it can be reached, so that logic has to be display aware. You can look at [the reference app] for some logic examples.

## Done when

- [ ] Define trusted app identity plus window key, placement before the first live frame and behavior when a display is absent or changes.
- [ ] Check two windows of one app, changed launch order and an unplugged display without losing the preferred placement.

## Log

- 2026-12-22T04:18Z The owner's goal, relayed by the apps' coordinator from T412, 2026-12-21: "The compositor should also be able to restore apps and their windows on restart, like macOS does. Let's add it as a goal and notify the kit coordinator."
  - So the brick is wider than putting back windows that apps reopen themselves: the desktop also starts the apps again that were open.
  - The coordinator's first reading of the parts, to be designed and shown to the owner before building: the session remembers which apps were running and starts them again (it is what starts programs today, spec 34); each app restores its own windows and their content from its database; the compositor puts each window back where it was by the app's identity and the window's key. An app that does not restore itself is still started, with a fresh window in its old place.
  - Open, for the design: which restarts count (signing in again, a restart of the machine, an update, a compositor crash), the person's control over it, and other toolkits' apps.
- 2026-12-23T17:31Z asked: You close a window, and an hour later you open that app again. Should its window come back where it was on the screen? An app of ours already comes back at the size you left it (being built now, T565). The place is the desktop's to keep, and today it forgets it: a window you open again is placed like a new one, in the middle. On a Mac, most windows come back where they were. I recommend the same: it returns to its place on the same display. If that display is gone, it opens where you can reach it, and the old place is kept for when the display returns. Either way, after a restart everything comes back as it was, as you decided before. It holds for windows that an app gives a name to, so a second window of the same kind is still placed as a new one. (1: Yes, always back where it was; 2: Only after a restart; otherwise like a new window; 3: Not yet: I will say more in the thread)
- 2026-12-24T18:47Z reworded: You close a window, and an hour later you open that app again. Should its window come back where it was on the screen? It is built that way since today's build, for every app of ours that has one window: it comes back at its place, with its size. It follows my recommendation and can still be changed. Files does not do it yet. When you close its last window and open Files again, that window counts as a new one and is placed like one. With a yes, Files' first window takes the place of the one you closed last. A second window beside it stays a new one. On a Mac, most windows come back where they were. If the display is gone, the window opens where you can reach it, and the old place is kept for when the display returns. Either way, what was open at a restart comes back as it was, as you decided before. (1: Yes, always back where it was; 2: Only after a restart; otherwise like a new window; 3: Not yet: I will say more in the thread)
- 2026-12-25T18:55Z A check of the windows' record is repaired (378ca2c4b, on the next joint tree; hosted job gh-51831692589).
  - It looked at the file while it was still being written: the compositor told it that nothing was due as soon as the write was handed on. Red by that twice, on 24 and 25 December, two lines each time.
  - Now nothing is due only once it is on the disk. With a disk made slow by 150 ms the step is green in 5 of 5; as it was, it stops at that same line in 5 of 5. What the desktop keeps, and when, is unchanged.
- 2026-12-25T22:34Z On main in 5d55b5004: the compositor's report says that windows' places are still due until they are on the disk, so the check no longer takes a slow disk for a second write.
- 2026-12-26T09:44Z answered: option 1 (Yes, always back where it was); Unless the app explicitly requests a special positioning. But yes, always in a place where it can be reached, so that logic has to be display aware. You can look at [the reference app] for some logic examples.
- 2026-12-26T09:51Z The coordinator, on the owner's answer: a window that is opened again is where it was, on the same display, and always where it can be reached (decision D245, in the next build).
  - Built for one display and for our own apps with one window. Files follows with T1490, which is free to start.
  - The reference app's logic is read, as the owner suggested. Ours does the same and also remembers which display it was. One case of theirs is still ours to do: a window that was maximized on one display and moved to another keeps the place it goes back to, carried over. It belongs to the return of displays (T985, step 5).
  - An app can already ask for a new place each time, or for one over its window. More comes with the first app that needs it.
- 2026-12-26T12:35Z The owner's answer is recorded as D245 (7f00d6db1): a window opens where it was, unless the app asks for something else, and always where it can be reached.
