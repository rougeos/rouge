---
id: T774
title: Dock: a folder can be pinned, Downloads first
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-28T17:33Z
---

## Goal

A person can pin a folder in the dock and get at what is in it without opening Files. Downloads is the reason for it.

The owner, 2026-12-23: "Idea for the dock: ability to pin a folder like macOS. Important for quick access to downloads."

It is an idea, not a settled design. The dock itself is not built yet (D80), so this comes with it or right after it.

Points for the design round, none of them decided:
- A press shows the folder's newest items in a panel above the dock, with their pictures. One press opens an item, and it can be dragged out into a window.
- A file dropped on the folder goes into it.
- Whether Downloads is pinned from the start, and whether the icon shows the newest file or a plain folder.
- A download that arrives or is still running shows there.

It should open at once: Files already keeps folders ready and has the pictures of files (T767), and Quick Look with Space (T102) fits here.

## Done when

- [ ] A design round with the owner: what the pinned folder looks like in the dock, what a press shows, and what is pinned from the start
- [ ] Any folder can be pinned, moved and taken away, and stays there after a restart
- [ ] The panel's first frame shows the items, measured with a folder of 1,000 files
- [ ] An item can be opened, dragged out and looked at with Space; a file dropped on the folder goes into it

## Log

- 2026-12-23T11:58Z Comes with the dock itself, which now has a task of its own: T780.
- 2026-12-28T02:39Z assigned: kit-coordinator
- 2026-12-28T02:39Z It is built with the dock (T780), whose third round is with the owner and has a folder in it. What this task adds is Downloads, files dropped on the folder, and downloads under way.
- 2026-12-28T15:57Z Begun on kit/t774-folders, on top of the 63rd's content. First step: Downloads in the dock, as the card or as a standard menu.
  - The reader stands with its tests (8 pass on the Mac, one needs Linux): a thread of its own with calls that wait, so that a folder that does not answer holds neither the desktop nor Node's file threads. The thread ends 5 s after its last reading.
  - Not decided, and shipped with the coordinator's lean until the owner has seen it: Downloads is in the dock from the start.
- 2026-12-28T15:57Z started
- 2026-12-28T16:24Z The first step runs: a press opens Downloads as a card over the dock, or as a standard menu of the 11 newest files; Open Folder, Show as Grid, Show as List and Remove from Dock are in its menu.
  - Seen in pictures of the running desktop (gh-52335002625). One fault found there and repaired: as a list, a press opened the card behind the menu too.
  - Its check with 1,000 files is running (gh-52336162407).
- 2026-12-28T17:33Z Main (the 64th) is merged in, and the first step is near its proof. Head b9d503cc0 on kit/t774-folders.
  - After the apps comes one line, then the folders, then the minimized windows, as in the settled prototype.
  - Found by looking at the running desktop, and repaired:
  - on a low screen the card's title was pushed under the menu bar. The card is now as high as there is room, and nothing that opens from the dock goes under the bar;
  - an app opened by a file from the folder had no sign of opening, nor the mark when it could not. It has both once the check says so.
  - Measured on a hosted machine without a graphics card: the card is there 155 to 170 ms after a press, with 4 files or 1,000 (a plain menu: 118). 1,000 files that arrive in a second cost the closed dock 50 to 70 ms of the processor and no picture.
  - Compositor: 442 checks and 564 unit tests passed (gh-52346667225).
