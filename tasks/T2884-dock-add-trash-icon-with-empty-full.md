---
id: T2884
title: Dock: add Trash icon with empty/full state, drag-to-trash, and Empty Trash menu
status: in-progress
owner: t2884-dock-trash
area: kit
created: 2026-12-31
updated: 2027-01-01T21:55Z
waiting: the owner
parent: T780
preview: canvas kit/t2884-dock-trash: Trash in the dock (T2884): large; Trash in the dock (T2884): try it; Trash in the dock (T2884): every size
priority: high
---

## Goal

Add Trash to the Dock (macOS-style right side of the dock, separated from apps/folders).

Owner, 2026-12-30 (M1 Air on Image 34):

we're missing a trash in the dock, and the ability to delete files from Files.

Design and build the Dock Trash item: shows empty vs full icon state, opens Trash in Files on click, supports drag-and-drop of files onto the Trash icon, and offers Empty Trash in its context menu (coordinating with Files/Apps and OS T783 for the Trash location and empty action).

## Thread

- 2026-12-31T07:40Z agent, iteration 1: A Trash for the dock, as you asked for on your laptop. Three drawings to choose from, at the right end of the dock, with made-up files.
  - Open Preview, "try it": drag a file onto the Trash, press the Trash, and right-click it for Open and Empty Trash. The row above changes the drawing, empty or full, the dock's size and the wallpaper.
  - "The three ideas" shows them side by side, down to the smallest size.
  - A, Bin: a gray metal can. When it is full, paper holds the lid up. Under a file that you hold over it, the lid lifts.
  - B, Basket: an open wire basket. When it is full, paper is heaped over the rim.
  - C, Swing Lid: a can in your accent color, like the folders. When it is full, paper sticks out of the top.
  - We would take A: it reads as a trash can at once, and nobody takes it for one more folder. B shows best whether it is full.
  - Nothing touches real files yet. The question before emptying is only a placeholder: Files will ask it.
  - In the real dock, opening and emptying come first. Dropping files on it follows, once files can be dragged out of Files.
  - Your turn: A, B or C?
- 2027-01-01T21:27Z owner: I don't like any of these icon options. Get the agent that drew the folders + the file icons to draw one. Looks at the macOS trash bin for reference.
- 2027-01-01T21:28Z agent, state: Seen: none of the three. Finding whoever drew the folders and the file icons
- 2027-01-01T21:29Z agent, state: A new drawing, by the folders' and files' rules, looking at the Mac's bin
- 2027-01-01T21:41Z agent, state: One repair in the drawing, then it is with you
- 2027-01-01T21:42Z agent, iteration 2: One new Trash, drawn by the rules of the folders and the files, with the Mac's trash as the reference: light and open, so that you look into it.
  - Full, white crumpled paper stands a little over the rim. With a file held over it, its mouth opens wider.
  - It is there in two versions: 1 is frosted, and the paper shows softly through it. 2 is solid, with three grooves pressed in. We would take 1.
  - 'Large' shows both beside a folder, a file and two apps. In 'Try it' you can drag a file onto it; the two switches at the top of the page change between 1 and 2, and between empty and full. 'Every size' shows it in the dock.
  - Your turn: 1 or 2, or what would you change?

## Done when

- [ ] Review Dock Trash placement and empty/full icon look with the owner (Open Preview if needed).
- [ ] Clicking Dock Trash opens Trash in Files; dragging files onto it moves them to Trash; context menu offers Empty Trash.
- [ ] Verified on Linux with behavior checks and landed on main.

## Log

- 2026-12-31T07:18Z assigned: t2884-dock-trash
- 2026-12-31T07:18Z A design round first: how the Trash looks, empty and full, its place at the dock's right end, and how it takes a file, over made-up files. The wiring waits for the Trash folder of each account (T783) and for Files (T2885).
- 2026-12-31T07:19Z Agreed with Apps: Files asks before it empties the Trash, and handles the files. The dock knows only whether the Trash is empty, and at most how many items it holds; never a name or an old place.
- 2026-12-31T07:21Z The dock hears of the Trash from Files, which runs from sign-in on anyway: not known, not available, or a count with a limit. Files does what is asked of it, and only by a press of the person.
- 2026-12-31T07:25Z preview: canvas kit/t2884-dock-trash: Desktop/Dock/Trash in the dock (T2884): try it; Desktop/Dock/Trash in the dock (T2884): the three ideas
- 2026-12-31T07:25Z Design round 1 ready on kit/t2884-dock-trash (a29ee509c0): three drawings of the Trash over made-up data, in the real dock. Iteration text written for the coordinator, not posted.
  - The question before emptying is a stand-in: Files asks it (T2885). Nothing is wired.
- 2026-12-31T07:39Z Tried the round on a hosted Linux runner, with test input, at 27321e7f38.
  - Drag, press, menu, Empty Trash and Cancel, keyboard, every switch, Start Over and Reduce Motion behaved as meant.
  - Repaired: the dragged file's picture hid the lifting lid, and the third drawing was cut off on the ideas sheet. A button now stands for the dock's keyboard key (Control-F3).
  - Still a design round over made-up data, nothing wired. The text for iteration 1 is not posted.
- 2026-12-31T11:35Z Empty Trash in the dock's menu waits for permanent removal (T2889), which is being redesigned. The Trash icon, opening it and the look that the owner chooses do not wait for it.
- 2026-12-31T22:31Z priority: high
- 2027-01-01T21:28Z started
- 2027-01-01T21:29Z The owner's word of 2027-01-01T21:27Z: none of the three icons. It is drawn anew in the hand of the folders and the file icons, with the Mac's trash as the reference for how it reads, and nothing copied from it.
  - Who drew the folders is in a session that has ended. A new agent learns from those drawings, their rules and what the owner said of them
- 2027-01-01T21:40Z preview: canvas kit/t2884-dock-trash: Trash in the dock (T2884): large; Trash in the dock (T2884): try it; Trash in the dock (T2884): every size
- 2027-01-01T21:40Z A new drawing of the Trash is on kit/t2884-dock-trash at 4748adc3a8, by the folders' and files' rules. With the coordinator for a look first; not posted to the owner.
  - A light open bin, seen from the front and a little from above. Full, white paper is crumpled in it and stands a little over the rim. Not in the accent, no lid.
  - One thing is shown in two versions: frosted, with the paper seen softly through the wall (my pick), or solid with three grooves pressed in like a folder's sign.
  - Under a held file the mouth is wider and a soft plate stands behind it. At 16 it is redrawn on whole pixels.
  - kit/joint-94 is merged in, and the three old drawings are gone from the branch.
  - Looked at off screen: large, and in the real dock at 48, 40, 32, 24 and 16, light and dark, over four wallpapers. Types pass. Not seen: the preview's own window, Linux, the dock's real see-through material.
- 2027-01-01T21:43Z Iteration 2 of the thread posted at 835d42e71b, after the coordinator's two looks. Behind the frosted wall the paper is now seen as crumpled paper, and the page has its own switches for 1 and 2, and for empty and full.
  - A check on a hosted runner is running: Open Preview's canvas, and in each version a file dragged onto the Trash and its menu.
- 2027-01-01T21:50Z The hosted check of iteration 2 passed at 835d42e71b (run gh-53204122746, Linux), and its pictures were looked at.
  - The canvas opens on Large, and the other two pages open from it.
  - In each version a file dragged onto the Trash went in, the Trash became full, its menu opened, Empty Trash asked first, and the Trash was empty again.
  - Found and repaired at 4d5c849e25: Large and Every size were wider than the preview's window, so part of them was cut off. Large is now smaller, and Every size shows empty and full side by side with the wallpaper as a switch. The drawings are unchanged.
  - The same check runs again on the new commit.
- 2027-01-01T21:55Z The hosted check passed again at 4d5c849e25 (run gh-53204917997, Linux): Large and Every size now show whole in the preview's window, and dragging, the menu and emptying work in both versions.
  - Iteration 2 waits for the owner's answer in the thread.
