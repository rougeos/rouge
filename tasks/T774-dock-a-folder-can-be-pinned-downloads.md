---
id: T774
title: Dock: a folder can be pinned, Downloads first
status: done
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-31T03:47Z
preview: canvas kit/t774-folders: A folder in the dock: four files; A folder in the dock: forty files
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

## Thread

- 2026-12-28T18:21Z agent, iteration 1: The Downloads folder in the dock is drawn and works on a test machine. Nothing waits for your answer; look when you like.
  - Open Preview shows it with four files and with forty.
  - The same on the running desktop, light and dark, is in the project folder under build/worktrees/t774-folders/build/t774/pictures/: four-light.png, four-dark.png, forty-light.png and forty-dark.png.
  - It is as settled in the design round: a card as wide as its files, the newest first, or a standard menu if you choose Show as List on the icon.
  - One thing is open for you: Downloads is in the dock from the start. Should it be?
  - Remove from Dock comes later, together with a way to put a folder back from Files. The preview's menu still shows it.
  - I looked at the pictures and tried it with a pointer on a test machine. I have not seen the preview's own window.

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
- 2026-12-28T17:38Z Kit coordinator: b9d503cc0 read and accepted for the 65th build, with one repair: the pause between two readings of a large folder follows what a reading costs.
- 2026-12-28T17:41Z Two repairs from the coordinator's reading of b9d503cc0; head 89865e65f.
  - A folder that takes long to read is read less often: the pause is five times what the last reading took, half a second at least. The test was seen red without it.
  - The folder is watched only after the reader's own thread has looked at it, so a share whose server is gone does not hold the desktop. The test was seen red with the old order.
  - Open, for the 66th: in the card a file that arrives moves the tiles at once, also under the pointer. New ones are to wait while the pointer is over the card.
- 2026-12-28T18:18Z First step ready: head f106b477d on kit/t774-folders, with the coordinator for the 65th.
  - Green: folders 21, dock 47, menu bar 67, the system menu's key 12 (gh-52350617091), folders again on the last head (gh-52354160826); compositor 442 checks and 564 unit tests (gh-52346667225); launcher 39 and switcher 12 (gh-52348602820).
  - All 16 faults of the folder check were seen red, five of them on an earlier head (a7305234c). One had not been seen until the check's bound was set from a measurement.
  - An app started from its menu in the dock comes in front: a new line of the dock's check, seen red alone with T2200's repair taken out (gh-52354172199).
  - Cost with the card closed, 1,000 files in a second: 40 to 80 ms of the processor. The first opening after a start takes 320 to 450 ms, later ones 155 to 200.
  - Not checked: x86_64, a real graphics card, a share whose server is gone.
  - Open: Downloads in the dock from the start (the owner's); Remove from Dock has no way back until Files can keep a folder in the dock; new files are to wait while the pointer is over the card.
  - Left out of this step: a download's progress, drag and drop.
- 2026-12-28T18:21Z preview: canvas kit/t774-folders: A folder in the dock: four files; A folder in the dock: forty files
- 2026-12-28T19:23Z The check that a folder's pictures are there from the first moment judged the card's fade wrongly and is repaired: green 8 times of 8, and red 3 times of 3 with its fault. In the 65th's joint tree.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). Downloads is in the dock, as a card or a menu. Left: any folder, a drag out, Space, a file dropped on it.
- 2026-12-31T00:26Z Cleared waiting: the owner (lead-coordinator inbox sweep, 2026-12-30): preview was FYI only ('Nothing waits for your answer'); branch kit/t774-folders stays intact.
- 2026-12-31T02:06Z Nobody at work on it now: the folder in the dock is on main. Left for later: any folder, a drag out, Space, a file dropped on it, and the owner's word on Downloads being there from the start.
- 2026-12-31T03:47Z done

## Result

On main since the 65th build: Downloads is in the dock, as a card or a menu.

What was left goes on in a task of its own.
