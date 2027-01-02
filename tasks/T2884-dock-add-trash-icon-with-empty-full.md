---
id: T2884
title: Dock: add Trash icon with empty/full state, drag-to-trash, and Empty Trash menu
status: in-progress
owner: t2884-dock-trash
area: kit
created: 2026-12-31
updated: 2027-01-02T11:08Z
parent: T780
preview: canvas kit/t2884-trash-glass: Trash in the dock (T2884): large; Trash in the dock (T2884): try it; Trash in the dock (T2884): every size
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
- 2027-01-02T08:00Z owner: Frosted option is good. Let's maybe try making it just a little wider. Also, drag and drop demo is buggy (files are too small).
- 2027-01-02T08:01Z agent, state: seen: frosted it is, a little wider, and the drag demo is being repaired with files of a real size
- 2027-01-02T08:14Z agent, iteration 3: The Trash is a little wider, and the drag demo is repaired. Close the preview and open it again.
  - Wider: about 8 percent at the rim, same height. The entries "large" and "every size" show it beside the width it had.
  - The demo ("try it"): the files are now as large as in Files. The one you hold is its icon and its name alone, somewhat see-through, and the one it came from is paler until you let go.
  - At this size the file covers the whole Trash in the dock. You see the Trash through it, but in light its open mouth is faint.
  - Tried with a scripted drag, frame by frame, light and dark. Emptying the Trash from its menu was not tried again this round.
  - On the real desktop a dragged file still has a piece of its window around it, as far as the code shows. That is a task of its own (T3207), and it will look as it does here.
  - Your turn: is the width right? And should the file you hold be more see-through, so that the open Trash shows better?
- 2027-01-02T08:53Z owner: Why are there two perspectives for the trash? Just options?
- 2027-01-02T08:54Z agent: Not options: it is one Trash, and the second one is how it looks while you hold a file over it.
  - Empty and full are seen from the same angle. The one with the larger opening is the same bin opening up for the file. It goes back once you let go.
  - In the "large" entry it is the third one of each row, and nothing there says so. That is my mistake.
  - In the dock you hardly see it, since the file you hold covers the bin. The gray square that lights up behind the bin says the same thing.
  - I would leave it out: one angle always, and only the gray square lights up. (my pick)
  - Should I leave it out, or keep the opening? And is the width right?
- 2027-01-02T08:57Z owner: Can we slightly lower the trash paper inside and move the bin itself very slightly up? Also, that might be another task, but we need a different section of the dock. Three total: pinned apps | current apps | pinned folders + trash.
- 2027-01-02T08:58Z agent, state: seen: the paper a little lower, the bin a little higher; the dock's three sections get a task of their own
- 2027-01-02T08:59Z agent: I am moving the paper slightly down and the bin very slightly up, and will show both here.
  - The three sections are now a task of their own: T3215, "Dock: three sections". The first drawing is being made.
  - It will also show where a minimized window could stand, and the Apps button with and without a line of its own.
  - The next round here lets you try the Trash both ways: opening for a file you hold over it, and keeping its one angle.
- 2027-01-02T09:01Z owner: Yes much better.
  - Y position is good. Paper could still be just a little lower.
  - Bin should stay as it is on drop, no need for the 3rd state.
- 2027-01-02T09:01Z agent, state: seen: the height stays, the paper goes a little lower again, and the third look is being removed
- 2027-01-02T09:05Z agent, iteration 4: The paper is a little lower again, and the Trash keeps its one look when you drop something on it. Close the preview and open it again.
  - The paper is 1 point lower at the dock's usual size. The bin has not moved. "Large" shows the paper as it was above, and the new one below.
  - At the very smallest size the paper stays where it was: any lower and it would vanish behind the rim. Full is hard to tell from empty at that size either way.
  - While you hold a file over it, only the gray square lights up. The file covers most of it, so in light mode it is faint. "Try it" shows it.
  - Emptying the Trash from its menu works in the demo too.
  - Your turn: is this the one? With your yes I build it into the real dock, together with what Files has to do for it. The width stays as it is now unless you say otherwise.
- 2027-01-02T09:14Z owner: Yes perfect, Ship it!
- 2027-01-02T09:15Z agent, state: seen: settled. The real Trash in the dock is being built
- 2027-01-02T09:33Z agent, state: trying the bin in a slightly translucent material; the real Trash goes on being built meanwhile
- 2027-01-02T09:42Z agent, iteration 5: The Trash is now slightly see-through, like frosted plastic. Close the preview and open it again.
  - “Large” shows it empty and full over a light, a dark and a colorful wallpaper. The switch at the top goes between “As it was”, “Slight” and “A little more”.
  - A little of the dock's color comes through the front, and when it is full you can see the paper inside, softly.
  - The difference shows most in dark mode and over colorful wallpapers. On a light dock it is subtle.
  - Shape, place, and the height of the paper are as you approved them.
  - Your turn: is “Slight” the one? That is my pick. With “A little more”, the empty Trash starts to look like clear glass.
- 2027-01-02T09:45Z owner: Slight is good. Ship it! Also, there's a slight canvas bug when there are images like that (or maybe because of blur). Zooming is very choppy and continues even after letting go of trackpad. Get another agent on that.
- 2027-01-02T09:46Z agent, state: seen: “Slight” is settled and goes into the real Trash; the choppy zoom gets a task and an agent of its own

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
- 2027-01-02T08:01Z The owner on iteration 2, in the thread, 2027-01-02 08:00Z: "Frosted option is good. Let's maybe try making it just a little wider. Also, drag and drop demo is buggy (files are too small)."
  - Settled: the frosted one. Round 3: a little wider, shown beside today's width, and the demo with files of their real size.
- 2027-01-02T08:03Z Round 3 started. Cause of the small files: the demo drew its own, 64 points in the window and 40 points, faint and nameless, while held. Files draws 96 points with the name, and the drag picture is that item as it is.
- 2027-01-02T08:10Z Round 3 ready on kit/t2884-dock-trash, not posted.
  - Frosted only, the rim 14 of the tile's 16 columns (was 13), same height; Large and Every size show it beside today's width.
  - 'Try it' shows Files' own 96 point icons with their names, and the dragged picture is that item, at that size, on the window's background.
  - Off screen, light and dark: press, drag, the mouth opens, drop, full, and a drop beside it leaves the file. Empty Trash was not repeated (its menu does not draw off screen on a Mac).
  - The picture on the desktop covers most of the Trash while it is over it.
- 2027-01-02T08:11Z Round 3 looked at by the coordinator: the wider Trash (509f2cc2dd) is right. Not posted yet: the file that is dragged in the demo sits on a white square, which is being taken away. The desktop's real drags seem to have the same fault; that gets a task of its own.
- 2027-01-02T08:12Z Agreed with Apps how the dock and Files work together:
  - Files tells the dock whether the Trash is empty, full or not known, and how many things are in it, never their names.
  - The dock asks Files to open it or to bring up its question before emptying; Files does both itself.
  - The Trash opens only for a dragged file that Files can really move there.
- 2027-01-02T08:13Z The demo's drag picture is now the 96 point icon and its name on a gray pill, see-through at 75%, with no tile or background, and the file it came from is paler. New off-screen drag, light and dark, looked at. The desktop's own drag picture still has the window's background: a fault of the product, to be filed.
- 2027-01-02T08:14Z Round 3 (4297c1fb1e) looked at by the coordinator in stills and a film of one drag, light and dark, and posted: the wider Trash, and a demo whose dragged file is its icon and name alone, 75 percent opaque.
- 2027-01-02T08:54Z The owner, in the thread, 2027-01-02 08:53Z: "Why are there two perspectives for the trash? Just options?" Answered: the second is the bin opening for a file held over it. Proposed to leave it out, with the gray square alone as the sign.
- 2027-01-02T08:59Z The owner, in the thread, 2027-01-02 08:57Z: "Can we slightly lower the trash paper inside and move the bin itself very slightly up? Also, that might be another task, but we need a different section of the dock. Three total: pinned apps | current apps | pinned folders + trash."
  - Round 4 has started: the paper lower, the bin higher.
  - The three sections get a task of their own.
  - Still open: whether the bin opens for a file held over it, and the width.
- 2027-01-02T09:01Z The owner, 2027-01-02T08:57Z: "Can we slightly lower the trash paper inside and move the bin itself very slightly up? Also, that might be another task, but we need a different section of the dock. Three total: pinned apps | current apps | pinned folders + trash."
  - Round 4 on the branch, not posted: the bin is 1 point higher at 48 (half a pixel cell at 16), the paper 1.5 points lower in it; the width is unchanged.
  - Whether it opens for a held file is not decided: a switch shows 'Opens for a file' and 'Stays as it is', and the large page shows both.
  - The dock's three sections are another task; the row was not touched.
- 2027-01-02T09:01Z The owner, in the thread, 2027-01-02 09:01Z, on round 4 (0beb9899f2): "Yes much better." "Y position is good. Paper could still be just a little lower." "Bin should stay as it is on drop, no need for the 3rd state."
  - Settled: the bin's height; one look for the bin, with the gray square alone under a held file.
  - Round 5 has started: the paper a little lower, the open drawing removed.
- 2027-01-02T09:05Z Round 5. Owner, 2027-01-02T09:01Z, having seen round 4: "Yes much better." "Y position is good. Paper could still be just a little lower." "Bin should stay as it is on drop, no need for the 3rd state."
  - Done on the branch: the paper lies 1 point lower at 48 and in proportion down to 24; the bin has not moved. The open drawing and its switch in the demo are gone: a held file is shown by the gray square alone.
  - At 16 points the paper is unchanged: lower by a pixel it would be flush with the rim and no longer read as full.
  - Checked: types pass; stills of the 3 entries light and dark; a scripted drag onto the empty and the full bin, light and dark; Empty Trash from the menu in the demo, by script, light and dark: it asks, then the bin is empty.
- 2027-01-02T09:05Z Round 5 is with the owner (4734e10725), looked at by the coordinator at every size, in light and dark, and with a file held over the full bin.
  - At 16 points the paper was not lowered: it would vanish behind the rim.
- 2027-01-02T09:15Z The owner, in the thread, 2027-01-02 09:14Z, on round 5 (4734e10725): "Yes perfect, Ship it!"
  - Settled: the look of the Trash, its width, its height, the paper, and one look under a held file.
  - Now the real one: the drawing onto today's main, a channel between Files and the dock for what the Trash holds, for opening and for emptying it, and the drop.
- 2027-01-02T09:16Z Agreed with Apps: a press on the Trash, and Empty Trash in its menu, start Files with that request, as any app is started; they work also when Files is not running. The dock learns from Files only whether the Trash is empty or full, and how many items it holds.
- 2027-01-02T09:22Z The Trash's branch has today's main (merge 3e7d285706, pushed).
  - Types, the component tests and the dock's unit tests pass; the three entries' stills are the same pixels as before the merge.
  - Not run: the dock's behaviour checks on Linux, and no workflow run.
  - Next: a one-page note on how Files and the dock talk, for the coordinator.
- 2027-01-02T09:24Z The one-page note on how Files and the dock talk is written and with the coordinator. Nothing of the channel is built.
  - Opening and emptying: two launch actions of Files, asked by the dock.
  - The state: Files reports it over the dock's own socket, each end checking the other.
  - The drop comes later on the same connection.
- 2027-01-02T09:25Z The drawing is on today's main (3e7d285706), its pictures the same to the pixel. The page on how Files and the dock talk is approved; the dock's half is being built.
  - Files reports over the dock's existing connection; each side checks through the system that the other is ours.
  - Until Files has reported once for an account, the dock shows no Trash, as today. So the dock's half can land first.
  - Both outside readers look at it before it lands.
- 2027-01-02T09:32Z Owner 2027-01-02: "One detail for the trash can icon: let's try drawing it with transparency, as if it was made of a slightly transculent material."
- 2027-01-02T09:33Z The translucent look is being drawn on a branch of its own (kit/t2884-trash-glass), solid beside slight beside a little more, empty and full, over light, dark and colorful wallpapers. Shape, place and everything else settled at 09:14Z stay. The building of the real Trash does not wait for it.
- 2027-01-02T09:40Z A translucent Trash is drawn on branch kit/t2884-trash-glass, for the owner to look at: the wall as it was, slight, or a little more, as a switch on the "large" and "try it" pages.
  - Checked: types pass; off-screen stills light and dark over a light, a dark and a colorful wallpaper. No workflow run.
- 2027-01-02T09:42Z preview: canvas kit/t2884-trash-glass: Trash in the dock (T2884): large; Trash in the dock (T2884): try it; Trash in the dock (T2884): every size
- 2027-01-02T09:46Z The owner, in the thread, 2027-01-02 09:45Z, on iteration 5 (03827f3534): "Slight is good. Ship it! Also, there's a slight canvas bug when there are images like that (or maybe because of blur). Zooming is very choppy and continues even after letting go of trackpad. Get another agent on that."
  - The bin is slightly translucent. The other two amounts and the switch come out.
  - The zoom is a task of its own.
- 2027-01-02T09:47Z Step 3: the dock's half is wired on the branch: Files's reports over the dock's service, what is kept over a sign-in, the description and menu of each state, and the two actions asked with the press. Node tests and types pass on the Mac. Still to do: the checks on Linux with a stand-in for Files, the specs' text.
- 2027-01-02T09:48Z Owner, 2027-01-02T09:45Z: "Slight is good. Ship it!"
  - On kit/t2884-trash-glass the switch and the other two amounts are gone; the drawing is the same as the one approved.
  - Checked: types and the components unit tests pass (452, 1 skipped); the drawings as text are identical before and after; stills light and dark match apart from where the switch was.
- 2027-01-02T10:02Z The branch has the settled look merged (the slightly translucent bin), a check of the dock's Trash with a stand-in for Files, and the text of what is built. The checks run on the branch.
- 2027-01-02T11:04Z Desktop 99 merged into the branch, and what the first runs found is repaired: the canvas entries that draw the whole dock show no Trash, one test no longer imports another, and two picture checks of the dock's Trash now wait for the picture to rest.
  - The dock's Trash check passes on Linux; broken on purpose in eight ways it failed each time. Runs of the kit and desktop checks on both processors are started. The join with Files' half waits for its commit.
- 2027-01-02T11:08Z The dock's half is done, on main's desktop 99 (c9eb8d4049). Its full runs on both processors have started.
  - The dock's own checks pass on Linux; broken on purpose in eight ways, each was caught.
  - Faults of the first full run were the work's own and are repaired: canvas entries with the whole dock opened a database, and two pictures were compared while they still changed.
  - It waits for Files' half (T3208): then the check with the real Files runs, and both outside readers see the whole.
