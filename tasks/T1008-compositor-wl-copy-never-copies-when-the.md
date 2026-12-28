---
id: T1008
title: Compositor: wl-copy never copies when the person has typed on
status: done
owner: t448-resize-corners
area: kit
created: 2026-12-23
updated: 2026-12-26T10:49Z
---

## Goal

A program that copies through a small window of its own, as wl-copy does, copies also when the person has typed on.

Since T511 a window that opens after a newer key stays behind and never gets the keyboard, so wl-copy hangs unseen: after two letters typed quickly in an editor, or 12 s after Return. A program without a sandbox had no other way to copy: the protocol that needs no window is offered to nobody (T609).

## Choice

May command-line tools read and set the clipboard at any time, as pbcopy and pbpaste do on the Mac?

Editors, tmux and scripts copy and paste with two small tools, wl-copy and wl-paste. On our desktop they do not work at the moment. They have to open a tiny window to get at the clipboard, and here a window nobody asked for never gets the keyboard.

There is a standard way that needs no window. I would offer it only to programs that run without a sandbox: today that is what you start in a terminal, and the desktop's own parts. Such a program can already read and change your files, so this gives it little that is new.

Apps in a sandbox, which is every app from a store, would not get it. For them nothing changes. Text that is only selected stays private, as you decided.

One limit: in the finished system Terminal opens into a dev environment, which will count as a sandbox. There these two tools would still not work. Copy and paste in Terminal then goes another way, which gets a task of its own and is not part of this question.

1. Yes: read and set, for programs without a sandbox
2. Only set, not read: copying from a terminal works, pasting with wl-paste does not
3. No: only the app whose window has the keyboard

Lean: 1

## Answer

- 2026-12-26T10:07Z wrote: We WILL NOT allow programs outside of a sandbox. Not sure where that idea comes from all of a sudden. We will allow terminals to run command line tools in dev environments. Think about how these dev environments, and the programs within them, should get clipboard access.

## Done when

- [x] A page of half a screen: the ways to mend it, what each lets a program do that it cannot do today, and a recommendation
- [x] The way chosen is built, with checks for two letters typed quickly and for a start long after the key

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
- 2026-12-23T20:33Z Built and green, not landed: branch kit/t1008-copy-tools at 41ca1455a, on top of T1007's a5c3ebc63.
  - Hosted job gh-51430171195 (arm64): the steps copy_tools (new), sandboxed, activation, toolkits, protocol and scrolling on both renderers, 0 failed; 277 unit tests; clippy clean. The whole check and x86_64 have not run.
  - The real tools by hand: wl-copy, wl-paste, tmux, setsid and Neovim copy and paste with no window made. wl-copy and wl-paste in one line no longer hang, 4 of 4.
  - In a sandbox they are refused the protocol, and wl-paste still hangs with the editor that called it. Terminal opens into a dev environment in the product (D502), and spec 05 plans to mark that as a sandbox: so this repairs development images only, and dev environments need an answer of their own.
  - X11 apps: the bridge does not use the protocol, so they paste only while one of them has the keyboard. There is no suite check for that.
- 2026-12-23T20:33Z checked: A page of half a screen: the ways to mend it, what each lets a program do that it cannot do today, and a recommendation
- 2026-12-23T20:33Z checked: The way chosen is built, with checks for two letters typed quickly and for a start long after the key
- 2026-12-23T20:41Z reworded: May command-line tools read and set the clipboard at any time, as pbcopy and pbpaste do on the Mac? Editors, tmux and scripts copy and paste with two small tools, wl-copy and wl-paste. On our desktop they do not work at the moment. They have to open a tiny window to get at the clipboard, and here a window nobody asked for never gets the keyboard. There is a standard way that needs no window. I would offer it only to programs that run without a sandbox: today that is what you start in a terminal, and the desktop's own parts. Such a program can already read and change your files, so this gives it little that is new. Apps in a sandbox, which is every app from a store, would not get it. For them nothing changes. Text that is only selected stays private, as you decided. One limit: in the finished system Terminal opens into a dev environment, which will count as a sandbox. There these two tools would still not work. Copy and paste in Terminal then goes another way, which gets a task of its own and is not part of this question. (1: Yes: read and set, for programs without a sandbox; 2: Only set, not read: copying from a terminal works, pasting with wl-paste does not; 3: No: only the app whose window has the keyboard)
- 2026-12-23T20:48Z Copy and paste in a dev environment has its own task now, for OS: T1031.
- 2026-12-23T21:21Z Ready, not landed: branch kit/t1008-copy-tools at e76af80f9, with T1007 and the bound on a copy's list of types in it. It waits for the owner's answer.
  - Hosted job gh-51438397511 (arm64): eight steps on both renderers, 0 failed; 280 unit tests; clippy clean. The whole check and x86_64 have not run.
  - The step copy_tools now says what each program was told, by name and in order, and how a copy ends. With the library broken in eight ways (gh-51436250881) every one was noticed.
  - The real tools were tried again by hand with this build: nothing changed.
- 2026-12-26T10:07Z answered: We WILL NOT allow programs outside of a sandbox. Not sure where that idea comes from all of a sudden. We will allow terminals to run command line tools in dev environments. Think about how these dev environments, and the programs within them, should get clipboard access.
- 2026-12-26T10:08Z The owner's answer (2026-12-26) is no to all three choices as I put them: no program runs outside a sandbox, so a way for such programs is not wanted.
  - What I built for them on `kit/t1008-copy-tools` does not land.
  - Next, as the owner asks: a page on how a dev environment, and the programs in it, get at the clipboard. Nothing is built before they have chosen.
- 2026-12-26T10:20Z The question is closed with the owner's words of 2026-12-26: "We WILL NOT allow programs outside of a sandbox. […] We will allow terminals to run command line tools in dev environments. Think about how these dev environments, and the programs within them, should get clipboard access."
  - What became of each part: the way for programs in no sandbox does not land, and its branch stays unmerged; the bound on a copy's list of types is on main already, the same code (75131a325); the first size sent at once (T1007) waits for the page on dev environments; that page is T1031.
- 2026-12-26T10:49Z done

## Result

Closed by the owner's answer of 2026-12-26: "We WILL NOT allow programs outside of a sandbox. […] We will allow terminals to run command line tools in dev environments. Think about how these dev environments, and the programs within them, should get clipboard access."

- The way built for programs in no sandbox does not land.
- The bound on how many types a copy may name is on main (75131a325).
- How a dev environment copies and pastes is T1031: the page is written and read by both coordinators.
- The first size sent at once (T1007) waits for that page's answer.
