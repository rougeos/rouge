---
id: T1008
title: Compositor: wl-copy never copies when the person has typed on
status: in-progress
owner: t448-resize-corners
area: kit
created: 2026-12-23
updated: 2026-12-23T20:11Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

A program that copies through a small window of its own, as wl-copy does, copies also when the person has typed on.

Since T511 a window that opens after a newer key stays behind and never gets the keyboard, so wl-copy hangs unseen: after two letters typed quickly in an editor, or 12 s after Return. A program without a sandbox had no other way to copy: the protocol that needs no window is offered to nobody (T609).

## Choice

May command-line tools read and set the clipboard at any time, as pbcopy and pbpaste do on the Mac?

Editors, tmux and scripts copy and paste with two small tools, wl-copy and wl-paste. On our desktop they do not work at the moment. They have to open a tiny window to get at the clipboard, and here a window nobody asked for never gets the keyboard.

There is a standard way that needs no window. I would offer it only to programs that run without a sandbox: what you start in a terminal, and the desktop's own parts. Such a program can already read and change your files, so this gives it little that is new.

Apps in a sandbox, which is every app from a store, would not get it. For them nothing changes. Text that is only selected stays private, as you decided.

1. Yes: read and set, for programs without a sandbox
2. Only set, not read: copying from a terminal works, pasting with wl-paste does not
3. No: only the app whose window has the keyboard

Lean: 1

## Done when

- [ ] A page of half a screen: the ways to mend it, what each lets a program do that it cannot do today, and a recommendation
- [ ] The way chosen is built, with checks for two letters typed quickly and for a start long after the key

## Log

- 2026-12-23T20:01Z started
- 2026-12-23T20:07Z Measured under the landed compositor, with the first-configure fault (T1007) worked around: foot 1.27, tmux 3.8, Neovim 0.13, wl-clipboard 2.2.1.
  - A copy after Return in foot works. Neovim's "+yy, a command in tmux and one started with setsid -f never copy: wl-copy waits behind for the keyboard.
  - Pasting is worse: after "+p Neovim waits for wl-paste and no longer answers, not after 30 s either. T1007 hides it today, as wl-paste ends at once: the two should land together, or this one first.
  - Under the compositor from before T511's second step all of these worked, with the terminal without the keyboard for 0.4 to 0.8 ms.
- 2026-12-23T20:07Z The page went to the coordinator: four ways, what each lets a program do, and a pick.
  - The pick: the protocol that needs no window (ext-data-control), offered to programs with no sandbox only, without the part for text that is only selected. wl-copy and wl-paste use it by themselves where it is there: tried under sway, no window made, both worked.
  - Counting what the terminal started as the terminal does not help in tmux or with setsid: those are not its children.
  - Waiting for the coordinator: the pick needs the owner's word.
- 2026-12-23T20:09Z asked: May command-line tools read and set the clipboard at any time, as pbcopy and pbpaste do on the Mac? Editors, tmux and scripts copy and paste with two small tools, wl-copy and wl-paste. On our desktop they do not work at the moment. They have to open a tiny window to get at the clipboard, and here a window nobody asked for never gets the keyboard. There is a standard way that needs no window. I would offer it only to programs that run without a sandbox: what you start in a terminal, and the desktop's own parts. Such a program can already read and change your files, so this gives it little that is new. Apps in a sandbox, which is every app from a store, would not get it. For them nothing changes. Text that is only selected stays private, as you decided. (1: Yes: read and set, for programs without a sandbox; 2: Only set, not read: copying from a terminal works, pasting with wl-paste does not; 3: No: only the app whose window has the keyboard)
- 2026-12-23T20:11Z Building the pick, to be ready on the owner's word: branch kit/t1008-copy-tools, on top of T1007's (they land together).
