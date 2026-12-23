---
id: T983
title: A size a person gave a window comes back after its app has chosen another
status: in-progress
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T19:12Z
---

## Goal

Once a person has resized a window by its edge, a size its app gives it later does not last. The next message from the compositor, sent when the keyboard leaves the window, carries the person's old size again, and the window goes back to it.

Seen with the framework's own app on our compositor, while T980 was looked at: a window of 1000 by 700 made 40 wider by its edge, then set to 800 by 600 by its own code, is 1040 by 700 again after a press on the desktop.

By reading, a window taken out of maximized has the same fault, since the size it was given back also stays in every later message.

## Done when

- [ ] A size the app gives its own window stays when the keyboard leaves it, also after a person has resized the window or it was taken out of maximized; a check sees it and fails without the repair

## Log

- 2026-12-23T19:12Z started: Taken with T980, as the same trial shows both.
- 2026-12-23T19:12Z Written on kit/d-window-keeps-size (from kit/base-d3), 7adec64c9: once a window's client has left the size it was given for one of its own, the compositor's messages give no size. A headless step, own_size, and a line in the framework's window size check look at it. Not compiled yet; the job gh-51415848365 runs both with and without the repair.
