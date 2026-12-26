---
id: T1724
title: Motion: Reduce Motion fades a movement, as the page says, and an app can tell that it is on
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T16:58Z
---

## Goal

With Reduce Motion on, something that slides into place appears at once. The page on motion (kit/docs/motion.md, the row "Move") says that it fades.

Found in two design rounds on 2026-12-26: the back swipe (T973), whose button goes at once instead of fading, and the menu bar over full screen apps (T1639).

An app cannot help itself: nothing tells it that the setting is on.

It is to be seen first whether the page or the program is wrong: a fade in place is what other pieces of the desktop do.

## Done when

- [ ] What a movement does with Reduce Motion is decided and is the same on the page and in the program
- [ ] An app can ask whether Reduce Motion is on, and is told when it changes, on Linux and on macOS
- [ ] A check with the setting on, seen red without the change
