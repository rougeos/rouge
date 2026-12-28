---
id: T780
title: Desktop: the dock
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-28T14:30Z
preview: canvas kit/t780-dock: Dock: choose; Dock: the folder card with few files; Dock: the folder card
---

## Goal

The dock at the bottom of the screen, as a real piece of the desktop's shell: the running apps, the apps a person keeps there, and the way back to a minimized window.

D80 decided that the desktop has one, and several decisions wait for it. It had no task of its own until now.

What already leans on it:
- Minimize does nothing until the dock exists (D202).
- An app that is starting, or does not respond, is shown there (T662, D230).
- The launcher opens from it and sits above it (D99).
- A folder can be pinned in it, Downloads first (T774).
- Any window can be moved from it (D202).

The canvas has a prototype of it, whose sizes, colors and behavior were its agent's choices and not the owner's.

## Choice

Is the folder card in the dock right now?

You asked for the two-line title from Files, and for the title and the button closer to the edge. Both are in.

- The title is the one of a Files window, with the number of items under it. The button is the one of a toolbar.
- Both stand 10 points from the edge, where it was 16. A switch shows 12 and 14 too. I would take 10: there the button follows the corner of the card best.
- One thing I changed without being asked: the card holds everything in the folder now, and you scroll. Before, it stopped at the newest 12.

Open Preview, page "Dock: choose": press Downloads in the dock. Two more pages show the card with many items, with few, with a long name, scrolled and empty.

The icons for Settings and for folders are questions of their own in your inbox.

1. Yes, build the dock like this
2. Yes, but with 12 points
3. Yes, but with 14 points
4. Not yet, see my note

Lean: 1

## Answer

- 2026-12-28T08:38Z wrote: Wrote some more feedback.

## Thread

- 2026-12-23T18:09Z agent, iteration 1: The dock, on a whole screen that works. In "Dock: choose", press icons, minimize and zoom a window, open Downloads, and right-click anything. Press Photos too: it never opens.
  - Seven choices, one switch each above the screen, my pick first:
  - Size: 48 pt, or 40.
  - The dock is always there, or hides until the pointer reaches the bottom edge. Always there costs a zoomed window 82 pt of height.
  - A press on the app in front does nothing, or minimizes it.
  - A running app has a dot, or a dot that is longer for the app in front.
  - A minimized window becomes its own small picture, or goes into its app's icon. In the icon, only the menu tells you it is there.
  - A pinned folder opens as a grid, or as a list.
  - The dock takes the wallpaper's tint as windows do, or not. The difference is small.
  - "Dock: what an icon can say" shows every state: starting, stuck, quit by a fault, asking for you, a download under way.
  - Downloads follows wherever Downloads is set to be. Invoices is an ordinary folder.
  - The app icons are the unsettled ones of T224. The two folders and the small window picture are stand-ins. None of them is judged here.
  - Some menu items and the Apps button do nothing yet. There is no Trash.
  - Your turn: which of the seven would you change, and is anything missing?
- 2026-12-23T23:23Z agent: A small change since iteration 1: Photos turns dark after 10 seconds now, not 3, because a healthy app on a slow machine can take that long. Until then its dot pulses. An app that quit by a fault can also be dismissed from its menu. Nothing else changed, and the seven questions are the same.
- 2026-12-26T09:54Z owner: - Give apps a little more space to breathe, also, make sure padding is same above and under.
  - Minimizing works great. I might tweak the animation, but that's a separate work track.
  - We need to support auto-hiding dock.
  - I don't love that the tooltip changes on an app while opening, it visible as soon as the user clicks and looks glitchy. Keep it as the app name.
  - The folder previews are messy. Use standard spacing + control sizes. Review design with other agents. I'll review when things look closer to done. Also, background should use transclucent material like windows.
- 2026-12-26T09:54Z agent, state: seen
- 2026-12-26T09:54Z agent, state: working on it: more room, the name that stays, the folder made anew and reviewed by other agents before you see it
- 2026-12-26T10:20Z agent, iteration 2: Iteration 2, from your answer. Open "Dock: choose".
  - What changed:
  - More room: 12 pt between the apps (it was 8), and 12 pt on every side, so the same above and under.
  - The name over an icon is always the app's name: while it opens, and also when it is slow, stuck or has quit. The icon and the first line of its menu say those.
  - The dock can hide automatically: use the switch above the screen, or right-click the first icon in the dock. Then move the pointer to the bottom edge.
  - The folder is made anew, with standard spacing, text and button, on the same translucent material as the windows. Press Downloads.
  - A folder shown as a list is now a plain menu.
  - Three other agents reviewed it, and what they found is fixed. One thing is left: a long file name can still be cut inside a word. That is in the library, not in the dock.
  - What I kept, because you did not mention it:
  - 48 pt icons, and the dock always there at first.
  - A second press on the app in front does nothing.
  - One dot under a running app.
  - A minimized window has its own picture at the end of the dock.
  - The two blue folder icons are stand-ins.
  - Your turn: is the dock right now, and is the folder?
- 2026-12-26T10:20Z agent, state: iteration 2 is up
- 2026-12-27T01:57Z owner: Much better. For the folder as grid one, let's try rounding the panel as much as our windows. The padding inside is still a little all over the place, but we're closer to the right design.
  - I don't like the folder icon itself. Get the Astra agent that worked on app icons to work on a folder icon to use in dock and in Files app (with special versions for documents, downloads, projects).
  - The list view is good: using a standard menu is the right call.
  - Bigger docker is better. Let's add the video app because I was a little worried that its purple wouldn't stand out enough on some background.
- 2026-12-27T01:57Z agent, state: seen
- 2026-12-27T01:58Z agent, state: Working on it: the panel's corners and the room inside it, and the video app in the dock. The folder icon goes to the coordinator, who can call the Astra agent.
- 2026-12-27T02:06Z agent, iteration 3: The open folder has a window's corners now, and one measure inside.
  - Room inside: 16 from the edge to the title, the button and the names, and 16 between one row and the next.
  - Files stand on one line, whatever their shape, so the room above each name is always the same.
  - A download shows its bar in the second line of its name, so it takes no more room than the others.
  - Files without a picture use the drawings from your round on Files' views.
  - Videos is in the dock. Its purple stands out about as well as the blue of Files, on all six wallpapers, light and dark.
  - In dark, two other icons come close to the dock's own color: Browser and Terminal. "Dock: over every wallpaper" is new and shows it. I would give those icons a thin lighter edge in dark. They can also stay as they are.
  - The new folder icon is being drawn by the icons agent with Astra, in T1907: a plain folder, Documents, Downloads and Projects. The two in the dock are still my stand-ins.
  - To try: "Dock: choose", then press Downloads in the dock.
  - Your turn: is the room inside the folder right now? And do Browser and Terminal get a lighter edge in dark, or stay as they are?
- 2026-12-28T06:18Z owner: We're getting to something pretty good.
  - The folder cards are almost there. First line with the title and button still need a bit of work. Maybe re-use the title from the Files app with two lines for title/subtitle, and have the button and title closer to the edge?
  - Settings icon is the only one that lacks contrast a little, get the coordinator to have the icons agent to give me more options.
  - How are we doing on our new folder icon that I requested a while back?
- 2026-12-28T06:23Z agent, state: Working on it: the folder card's first line, with the title of a Files window and less room to the edges.
- 2026-12-28T06:40Z agent, iteration 4: The folder card has the title of a Files window now, with the number of items under it, and the title and the button are closer to the edge.
  - Both stand 10 from the edge; it was 16. I also tried 12 and 14, and they are on a switch, so you can compare. 10 is my pick: the button follows the card's corner best there.
  - The card now holds everything in the folder, and you scroll. Before, it stopped at the newest 12. A fourth line shows, fading, so you can see that there is more. This makes the card a little taller.
  - Dock: choose has the card where it opens: press Downloads in the dock.
  - Dock: the folder card has it with many items, with one line, and with a long name, over a light and a dark wallpaper. Another page has it scrolled down, and empty.
  - The number of items is what Files says too. Files shows no size there, so neither does the card.
  - I looked at all of this in pictures, and tried opening and scrolling with a pointer on a test machine. I have not seen the preview's own window.
  - The Settings icon and the new folder icon are with the agent who draws the icons. The folder icon is waiting for your choice in its own task, T1907.
  - Your turn: is the card's first line right, and is 10 the distance?
- 2026-12-28T08:37Z owner: - The scrollbar in the popped out folder needs to be rounded corner aware. And we need a standard way to deal with this so that we don't keep on re-implementing the same thing. Forward to kit agent.
  - The items need more space at the top of the scrollview. When selected, they're inside the fade. They also need more space vs the header in general.
  - Let's try with 16pt to the left of the title/subtitle.
  - Not sure "Open in Files" is needed. Of course it's going to be in files. Maybe just Open folder?
- 2026-12-28T08:38Z agent, state: Working on it: more room above the items, the title at 16, and the button's words. The scroll bar and the corners go to the kit coordinator.
- 2026-12-28T08:52Z agent, iteration 5: The folder card has more room under its first line, and a pressed item is clear of the fade.
  - A pressed item was inside the fade because the first line of items stood right at the top of the list. There is room above it now, and more room under the title and the button, also while you scroll.
  - The title and the number of items start 16 from the left, right above the names. The button stays 10 from the top and the right.
  - The button says Open Folder. So do the folder's menu and the list view.
  - The scroll bar stops short of the card's rounded corner, and starts level with the first item. A standard way for every rounded frame is with the kit coordinator, as you asked.
  - I took the switch for 10, 12 and 14 away.
  - To try: Dock: choose, then press Downloads in the dock, scroll, and press an item in the first line.
  - I looked at all of this in pictures and tried it with a pointer on a test machine. I have not seen the preview's own window.
  - Your turn: is there enough room now, and is the title right at 16?
- 2026-12-28T08:53Z owner: Better.
  - Scrollbar doesn't end at the right place at the top (there's no rounded corner at the top, it should end higher).
  - Also as a check: is the spacing above and below the button (vs the scrollview) the same?
- 2026-12-28T08:53Z agent, state: Working on it: the scroll bar up to the top of the list, and the same room above and below the button. It was 10 above and 12 below; both will be 10.
- 2026-12-28T09:00Z agent, iteration 6: The scroll bar in the folder card goes up to the very top of the list now. At the bottom it still stops short of the rounded corner.
  - The space around the button was not the same: 10 above and 12 below, down to the list. It is 10 and 10 now.
  - A pressed item is still clear of the fade.
  - To try: Dock: choose, then press Downloads in the dock and scroll.
  - I looked at this in pictures and measured it with a pointer on a test machine. I have not seen the preview's own window.
  - Still waiting for your choice, each in its own task: the folder icon (T1907) and the Settings icon (T2310). They go into the dock once you have chosen.
  - Your turn: is the folder card right now, and with it the look of the dock, apart from those two icons?
- 2026-12-28T09:16Z owner: Looks pretty good. Show me examples with just 1 file, and with just 2 files, and also an empty folder.
- 2026-12-28T09:17Z agent, state: Working on it: a page with one file, two files and an empty folder.
- 2026-12-28T09:22Z agent, iteration 7: One file, two files and an empty folder are on a page of their own: Dock: the folder card with few files.
  - Each is there twice, side by side. On the left the card is as wide as always, which is four files. On the right it is only as wide as its files, and never narrower than two.
  - My pick is the right one. With one file, the wide card is mostly blank. With two files, the narrow card is just full.
  - What it costs: the narrow card has less room for the folder's name, so a long name fades out sooner. And the card's width changes from folder to folder.
  - From four files on, both are the same. In Dock: choose the card is still always wide, until you have chosen.
  - I looked at this in pictures, light and dark. I have not seen the preview's own window.
  - Your turn: which width? And is the look of the dock settled with that, apart from the folder icon (T1907) and the Settings icon (T2310)?
- 2026-12-28T09:40Z owner: Let's go for "as wide as its files", with a min of two files fro the width.
  - Show me two more versions for that: 1 where we center a single file. And 2 where we adapt to the width of a single file by replacing the button by an iconbutton.
- 2026-12-28T09:41Z agent, state: Working on it: a single file in the middle of the card, and a card only one file wide with an icon button.
- 2026-12-28T09:49Z agent, iteration 8: The card is now as wide as its files, from two files to four, in the dock too. An empty folder is two files wide.
  - **Dock: the folder card with one file** shows your two versions beside the present one, each with one file, with Downloads while its only file is arriving, and with long names.
  - **1. The file in the middle.** Two files wide, "Open Folder" as it is.
  - **2. A narrow card.** One file wide, with an open folder as the icon button. Its name, "Open Folder", shows when the pointer rests on it.
  - What the narrow card costs is the title: 62 points are left for it. "Invoices" fits, "Downloads" is already cut.
  - My pick is 1: the title fits in more cases, and the button stays the same whatever is in the folder.
  - To try them live, open **Dock: choose** and press the last folder, Invoices, which now has one file. The switch "A single file" above the screen changes between the three.
  - Your turn: 1, 2, or the file at the left?
- 2026-12-28T09:54Z owner: Ok. Let's do 2 item width as minimum, but with the single item centered (no need for the iconbutton).
- 2026-12-28T09:54Z agent, state: Working on it: the single file in the middle, the other versions out.
- 2026-12-28T09:59Z agent, iteration 9: The folder card is as you chose: as wide as its files, never narrower than two, and a single file stands in the middle. The icon button and the switch are gone.
  - **Dock: choose** has it live. The last folder in the dock, Invoices, has one file; Downloads has many.
  - **Dock: the folder card with few files** shows three files, two, one, and an empty folder.
  - I looked at it in pictures, light and dark, and opened it with a pointer on a test machine. I have not seen the preview's own window.
  - Two choices are still yours, each in its own task: the folder icon (T1907) and the Settings icon (T2310). They go into the dock when you have chosen, and need not hold up the rest.
  - Your turn: is the look of the dock right now, apart from those two icons, so that building the real one can start?
- 2026-12-28T10:03Z owner: We might need to tweak the progress bar that appears on the folder, but pass that info to the agent working on the folders icons. For the work here we're done. Ship it.
- 2026-12-28T10:03Z agent, state: Seen: the look is settled. The progress bar goes to the agent who draws the folder icons.
- 2026-12-28T11:05Z agent, state: The look is settled and ready to land. The plan for building the real dock is with the coordinator.

## Done when

- [x] A design round with the owner from the prototype: size, material, what a press and a second press do, the mark of a running app, whether it hides, where a minimized window goes
- [ ] Built as a piece of the shell on our own compositor, with the space it reserves declared, seen in the image
- [ ] A window can be minimized to it and brought back; the frame's minimize button is live
- [ ] Which app has which windows comes from the compositor's list, given to the shell only

## Log

- 2026-12-23T17:18Z assigned: t061-frost
- 2026-12-23T17:18Z started
- 2026-12-23T17:19Z Started: the design round first, in the canvas, on kit/t780-dock. No code of the real dock.
  - Taken in: a pinned folder (T774), and the look of an app that is starting or does not respond (T662).
  - From the apps coordinator: a pinned Downloads follows where Downloads is set to be (T658, T716); an ordinary pinned folder keeps its place. The sample shows both.
  - No app icon is on main yet but a placeholder: the drawn set waits for the owner's answer in T224. Asked the coordinator whether the round may show it.
- 2026-12-23T17:34Z The prototype is written on kit/t780-dock (d528e5630), group Prototypes/Dock.
  - A live screen with a switch for each question: size, always there or hides, the press on the app in front, the running mark, where a minimized window goes, a folder as grid or list, the tint. A second entry shows every state of an icon (T662).
  - Looked at off-screen in light and dark, with the tint and without. Now a hosted trial presses, minimizes and hides, to see it move before anyone else does.
- 2026-12-23T17:47Z Iteration 1 is ready and waits for the coordinator's look; the owner has not been asked yet (0c50c38ad).
  - A hosted trial with a real pointer went through it: minimize and back, start, late, Force Quit, a folder, hiding. All as meant.
  - It found two faults that still pictures could not show, both fixed: the window turned see-through on its way to the dock, and its picture hung outside the dock until the bar had grown.
  - Not driven yet: the second options for the press and for where a window goes, dragging, and the motion in dark.
  - The preview waits for the joint tree to be on main: until then opening it would compile on the owner's machine.
- 2026-12-23T18:03Z Rule for the real piece, from the coordinator: a stuck app's spinner turns for 10 seconds, then stays as a still sign, so that a stuck app never keeps the dock drawing.
  - The prototype does it already. Measured in a hosted trial: 16 frames in a second while it turns, none in the 2 seconds after it has stopped.
- 2026-12-23T18:03Z The coordinator looked at iteration 1; its changes are in.
  - An app's menu lists its windows by their own names (Documents), with a mark on the one in front.
  - Names of files are cut in the middle (T861), and the pointer resting on one shows it whole.
  - Main is merged in. The second options, a drag and the zoom button were driven with a real pointer: a window followed a drag late just after it had moved, and that is fixed.
  - Next: the pictures again on main's module when its workflow has made it, then the preview and iteration 1.
- 2026-12-23T18:09Z preview: canvas kit/t780-dock: Dock: choose; Dock: what an icon can say
- 2026-12-23T18:10Z Iteration 1 is posted and waits for the owner (e97a9e8cf, main merged in).
  - The last hosted trial with a real pointer is as meant, both second options, a drag and the zoom included.
  - Not seen: the motion at full speed or in dark, and combinations of the second options.
- 2026-12-23T19:34Z For the real piece, from T511's second landing (2e601de39):
  - What the dock starts needs a token handed on, or its window opens behind the one in front. launchEnvironment() gives it, asked for at the press.
  - Which apps ask for attention is in the shell feed's state line, under attention; the piece needs readsShellFeed. It gives no number, which is the state iteration 1 shows as "Asks for you".
  - Where it is written: kit/docs/shell-surfaces.md and desktop/compositor/docs/activation.md.
- 2026-12-23T23:23Z The prototype follows T662's accepted design (42ec42d41):
  - An app is called slow to open after 10 seconds, not 3; one that does not answer, after 3.
  - The menu of an app that quit by a fault has Open and Dismiss.
  - A hosted trial with a real pointer is as meant. Dismiss itself was not pressed: no app quits by a fault in the live sample.
  - Rule for the real piece, on an opening quicker than 0.3 s: the dot comes at the press, and only the pulse and the words "is opening" wait 0.3 s. A press is always answered, and nothing flashes, since the dot is the one a running app has.
- 2026-12-26T09:54Z The owner on iteration 1, 2026-12-26 09:54Z, in the thread:
  - "Give apps a little more space to breathe, also, make sure padding is same above and under."
  - "Minimizing works great. I might tweak the animation, but that's a separate work track."
  - "We need to support auto-hiding dock."
  - "I don't love that the tooltip changes on an app while opening, it visible as soon as the user clicks and looks glitchy. Keep it as the app name."
  - "The folder previews are messy. Use standard spacing + control sizes. Review design with other agents. I'll review when things look closer to done. Also, background should use transclucent material like windows."
- 2026-12-26T10:01Z Iteration 2 is drawn on the branch at 5a5ed09c7, from the owner's answer to the first; not posted yet.
  - The dock: 12 pt between the apps and 12 on every side, so above and under are equal (it was 8, 8 and 10).
  - The name over an icon is always the app's name. How it is doing is on the icon and in the first line of its menu.
  - Hiding by itself is set in the dock's own menu too.
  - The folder is made anew: Files' large-icon tile, a header with one regular button, 12 pt inside, on the same tinted material as the dock. A download under way is an ordinary tile with a bar. As a list it is a plain menu.
  - Checked: types clean, every entry drawn off screen in light and dark. Under way: a hosted trial with the pointer (gh-51931694664), and a design review by three other agents.
- 2026-12-26T10:04Z Three agents reviewed the drawing, and their points are in at 707e31901.
  - The folder: its text had no size and came out at 14 pt; it is the standard 13 on 16 now. Tiles are 112 wide, so two names never touch. 12 pt to what is seen on every side. The button is the one for the material. A download's icon is as dark as the others.
  - The name over an icon is the library's own tooltip. The list says how many items the folder has.
  - The first hosted trial (gh-51931694664) had two steps not as meant, both faults of the drive: an old height, and a decoration that its tree does not hold. The pictures show the slow app darkened, with its menu saying why. The drive now reads the drawn frame; it runs again as gh-51932121037.
- 2026-12-26T10:08Z Iteration 2 is with the coordinator for a look before the owner sees it: 9d5d76df4.
  - The second trial (gh-51932121037): every step as meant but the folder's size, which the drive read while it was springing open. At rest it is 456 by 366. A last run on this head is going (gh-51932513976).
- 2026-12-26T10:11Z The last trial (gh-51932513976, on 9d5d76df4): 20 steps as meant, one not, the folder's size again.
  - Correction of the entry before: it was not read while springing open. At rest it is 458 by 368 on that 1x screen: the 456 by 366 drawn, and its hairline, a point wide on each side there. The width is counted in the picture.
  - The number is corrected in the drive at 6bf675b0e, not run again. The look is unchanged.
- 2026-12-26T10:20Z The coordinator looked at iteration 2 and had it posted.
  - What the build of the real dock needs, from this round:
  - A popover on the material: the library's own is opaque, so the folder's surface is made by hand in the prototype, on the popover's measures.
  - Arrow keys in the open folder. Today each item is a stop of Tab.
  - The state of an app (opening, slow, not answering, quit) said to assistive technology as a description, since the name no longer says it.
  - After the owner has answered here and on T777: the tile (icon, name, a picture's corner) stated once in the library, for this folder and Files' grid.
- 2026-12-27T01:58Z The owner answered iteration 2 (2026-12-27T01:57Z), in their words: "Much better. For the folder as grid one, let's try rounding the panel as much as our windows. The padding inside is still a little all over the place, but we're closer to the right design."
  - "I don't like the folder icon itself. Get the Astra agent that worked on app icons to work on a folder icon to use in dock and in Files app (with special versions for documents, downloads, projects)."
  - "The list view is good: using a standard menu is the right call."
  - "Bigger docker is better. Let's add the video app because I was a little worried that its purple wouldn't stand out enough on some background."
  - Settled: a folder as a list is a standard menu; the bigger size (48 pt tiles).
  - Next, in this round: the grid panel's corners as a window's, one measure for the room inside it, and Videos in the dock over the backgrounds.
  - The folder icon is a piece of work of its own, for another agent: passed on to the coordinator.
- 2026-12-27T02:02Z The third look is drawn (184994595 on kit/t780-dock), and with the coordinator before it is posted.
  - The folder's grid: a window's corners; 16 from the edge to the title, the button and the names, and from row to row; pictures stand on one line; a download's bar is in the second line of its name; the kinds of file are T1128's drawings at 64.
  - Videos is in the dock. A new entry, "Dock: over every wallpaper", shows the dock's apps on all six, light and dark.
  - The purple's contrast with the dock's material is 2.2 at its worst, light and dark; Files' blue is at 2.0 to 2.4. In dark, Browser, Terminal and Agents are at 1.0 on most wallpapers: only their rim and symbol carry them.
  - For the real build: the framework has no accessibility role for a progress bar.
  - Types clean, all entries drawn off screen. Under way: the hosted trial with the pointer (gh-52041695030).
- 2026-12-27T02:05Z preview: canvas kit/t780-dock: Dock: choose; Dock: over every wallpaper; Dock: what an icon can say
- 2026-12-27T02:06Z Posted as iteration 3, after the coordinator's yes. The hosted trial with the pointer (gh-52041695030, at 184994595): 21 checks, all as meant; I looked at its pictures of the open folder, light and dark, and of the dock that hides staying while a folder is open.
  - One of its checks says less than its name: "stays with a folder open" reads only that the folder is open, not where the dock is. The picture shows the dock in place.
  - The posting tool asked for one canvas fix of main's (T1616), which is on the branch now. After it: types clean, all 11 entries drawn off screen; the trial was not run again.
  - The folder icon is T1907 now, with the icons agent and Astra. They have what the dock needs from it.
  - Not seen: motion at full speed, and the canvas window itself.
  - Waiting for the owner: the room inside the folder, and a lighter edge on Browser and Terminal in dark.
- 2026-12-27T02:28Z From the icons agent (T1907): four folders are drawn, in three ideas, and wait for the coordinator's look. They come into the dock when the agent says so.
  - Their folder ends higher than my stand-in, so the bar of a download moves with them: from 0.74 of the tile down to 0.84, which is 5 points at 48 and 4 at 40. In the third idea that room is about half as high, and the bar would have to be thinner.
- 2026-12-28T06:04Z priority: high
- 2026-12-28T06:23Z The owner's answer to iteration 3 (2026-12-28T06:18Z), in their words:
  - "We're getting to something pretty good."
  - "The folder cards are almost there. First line with the title and button still need a bit of work. Maybe re-use the title from the Files app with two lines for title/subtitle, and have the button and title closer to the edge?"
  - "Settings icon is the only one that lacks contrast a little, get the coordinator to have the icons agent to give me more options."
  - "How are we doing on our new folder icon that I requested a while back?"
  - Settings' icon and the folder icon are with the icons agent, by the coordinator. Iteration 4 is the card's first line, in all the states of the card.
- 2026-12-28T06:27Z Iteration 4 is written (572443add), with main merged in.
  - The folder card's first line is a Files window's own, from the library: the title with the count under it, and a toolbar's button, 28 high.
  - The title and the button stand 12 from the edges to start with; 10 and 14 are on a switch.
  - The card now holds everything in the folder and scrolls; it showed the newest 12 before. The fourth line shows half, so that it is seen that there is more.
  - A new page, "Dock: the folder card", has every state over a light and a dark wallpaper: many items, scrolled, one line with a download, a long name, empty.
  - Pictures and the pointer trial: gh-52239477714.
- 2026-12-28T06:29Z The first job (gh-52239477714) drew nothing: the build refuses a call inside a message, and types do not see that. Fixed in 6b48a7183.
  - Found by reading in the same step: the card's width was fixed outside its border, one point off center at scale 2. It is inside now.
  - Sent again as gh-52239812702, which compiles first and stops at the first error.
- 2026-12-28T06:35Z Looked at every picture of gh-52239812702 (6b48a7183); the pointer trial passed whole.
  - Good: the title beside a Files window reads as the same thing, and the dock, the list and the icons are as before the merge.
  - My pick for the distance is 10. At 8 the title comes into the corner's curve; at 12 and 14 the button looks rounder than the corner around it.
  - Repaired after looking: the fourth line showed only a sliver, scrolled items ran up to the first line with no room, and the states page was cut off after two of its states. It is two pages now.
- 2026-12-28T06:40Z preview: canvas kit/t780-dock: Dock: choose; Dock: the folder card; Dock: the folder card, scrolled down and empty; Dock: over every wallpaper; Dock: what an icon can say
- 2026-12-28T06:40Z Iteration 4 posted, from a56602752. Pictures and pointer trial: gh-52240703160, 21 pages drawn, the trial passed whole.
  - Measured in the trial: title 10 from the side, button 10 from the side and from the top, the middle of the title on the middle of the button.
  - Every picture of the card looked at, light and dark, over the light and the dark wallpaper, and the two other distances.
  - Main's native module fits the branch, so Open Preview compiles nothing.
  - Not looked at: the preview's own window.
- 2026-12-28T06:47Z asked: Is the folder card in the dock right now? You asked for the two-line title from Files, and for the title and the button closer to the edge. Both are in. - The title is the one of a Files window, with the number of items under it. The button is the one of a toolbar. - Both stand 10 points from the edge, where it was 16. A switch shows 12 and 14 too. I would take 10: there the button follows the corner of the card best. - One thing I changed without being asked: the card holds everything in the folder now, and you scroll. Before, it stopped at the newest 12. Open Preview, page "Dock: choose": press Downloads in the dock. Two more pages show the card with many items, with few, with a long name, scrolled and empty. The icons for Settings and for folders are questions of their own in your inbox. (1: Yes, build the dock like this; 2: Yes, but with 12 points; 3: Yes, but with 14 points; 4: Not yet, see my note)
- 2026-12-28T08:38Z answered: Wrote some more feedback.
- 2026-12-28T08:38Z The owner on iteration 4 (2026-12-28T08:37Z), in their words:
  - "The scrollbar in the popped out folder needs to be rounded corner aware. And we need a standard way to deal with this so that we don't keep on re-implementing the same thing. Forward to kit agent."
  - "The items need more space at the top of the scrollview. When selected, they're inside the fade. They also need more space vs the header in general."
  - "Let's try with 16pt to the left of the title/subtitle."
  - "Not sure "Open in Files" is needed. Of course it's going to be in files. Maybe just Open folder?"
  - The first is forwarded to the kit coordinator; the other three are iteration 5.
- 2026-12-28T08:40Z Iteration 5 is written, and its pictures are being drawn (gh-52258646141).
  - Why a pressed item was inside the fade: a list fades its outermost 4 points at rest, and the first item stood right at the list's top. It stands 8 below now.
  - The title starts 16 from the side, where the names start. The button stays 10 from the top and the side. The switch for that distance is gone.
  - "Open Folder" in place of "Open in Files": on the button, in the folder's menu and in its list.
  - The scroll bar: the list ends in the card's own lower corners, and the library keeps a bar clear of a list's own corners. The standard way for a corner drawn by a frame is with the kit coordinator (message of today).
- 2026-12-28T08:45Z Looked at the pictures of ec5069bdd (gh-52258646141). The title, the button's words, the pressed item and the bar at the lower corner are right.
  - Changed after looking: 12 under the first line in place of 8, so that there is more room while the list is scrolled too; and the bar starts level with the first item, not 8 above it.
  - The run was red for one check of mine: the button is as wide as its words, and its place is rounded to a pixel (9.9 for 10). The check allows half a pixel now.
  - Sent again as gh-52259458551, with a second trial on the card with both faults put back.
- 2026-12-28T08:52Z Iteration 5 posted, from a3ec3a9ba. Pictures and pointer trial: gh-52259458551, 21 pages drawn, the trial passed whole.
  - Measured: title 16 from the side; a pressed item 20 below the button and 8 below the list's top; the bar's tip 12 above the card's end, and its start level with the first item.
  - The checks for the pressed item and for the bar at the corner were seen to fail with both faults put back, and no other check failed.
  - Every picture of the card looked at, light and dark, over the light and the dark wallpaper.
  - Not looked at: the preview's own window.
- 2026-12-28T08:53Z The owner on iteration 5 (2026-12-28T08:53Z), in their words:
  - "Better."
  - "Scrollbar doesn't end at the right place at the top (there's no rounded corner at the top, it should end higher)."
  - "Also as a check: is the spacing above and below the button (vs the scrollview) the same?"
  - It was not the same: 10 above and 12 below. Both become 10.
- 2026-12-28T09:00Z Iteration 6 posted, from ce38f13d4. Pictures and pointer trial: gh-52260768002, 21 pages drawn, the trial passed whole.
  - Measured: 10 above the button and 10 below it, to the list; the bar starts at the list's top edge and ends 12 above the card's end.
  - On the card of iteration 5 the checks for these two points and for the card's height fail, and no other.
  - Every picture of the card looked at, light and dark. Not looked at: the preview's own window.
- 2026-12-28T09:17Z The owner on iteration 6 (2026-12-28T09:16Z), in their words:
  - "Looks pretty good. Show me examples with just 1 file, and with just 2 files, and also an empty folder."
  - A page of its own for the three. Each is drawn twice: the card as wide as always, and one only as wide as its files.
- 2026-12-28T09:22Z preview: canvas kit/t780-dock: Dock: the folder card with few files; Dock: choose; Dock: the folder card; Dock: the folder card, scrolled down; Dock: over every wallpaper; Dock: what an icon can say
- 2026-12-28T09:22Z Iteration 7 posted, from 7cb0e0b76. Pictures and pointer trial: gh-52264464817, 22 pages drawn, the trial passed whole.
  - A page with one file, two files and an empty folder, each in two widths. My pick is as wide as its files, two at least.
  - The pictures of the new page looked at, light and dark. Not looked at: the preview's own window, and the narrow card where it opens over the dock.
- 2026-12-28T09:41Z The owner on iteration 7 (2026-12-28T09:40Z), in their words:
  - "Let's go for "as wide as its files", with a min of two files fro the width."
  - "Show me two more versions for that: 1 where we center a single file. And 2 where we adapt to the width of a single file by replacing the button by an iconbutton."
  - Settled by the first: the card's width follows its files, two at least and four at most. It goes into the dock itself now.
- 2026-12-28T09:44Z Iteration 8 is built (71032df28 on kit/t780-dock); types pass, the pictures are being drawn (gh-52268823917).
  - The card is as wide as its files, in the dock too.
  - A single file has three versions beside each other: at the left, in the middle, and a card one file wide with an icon button.
  - In the dock, Invoices now has one file, with a switch above the screen for the three.
- 2026-12-28T09:49Z preview: canvas kit/t780-dock: Dock: the folder card with one file; Dock: choose; Dock: the folder card with few files
- 2026-12-28T09:49Z Iteration 8 is posted (head 61a2efc25).
  - Seen in the pictures, light and dark: the three versions of a single file, the card over the dock's icon in both new ones, two and three files, an empty folder, and the full card.
  - On the narrow card the title has 62 points: "Downloads" is cut.
  - The first job's pointer trial stopped at a fault of its own reading (with a card open the tree has nothing under it); repaired, and running again as gh-52269655374.
- 2026-12-28T09:54Z The owner on iteration 8, in their words:
  - "Ok. Let's do 2 item width as minimum, but with the single item centered (no need for the iconbutton)."
  - Settled: the card is as wide as its files, two at least and four at most; a single file stands in the middle. The narrow card and its icon button go.
  - A correction: the narrow card left its title 64 points, not 62 as said before; "Downloads" needs 70.
- 2026-12-28T09:54Z The card with the owner's choice is a8ec25f35 on kit/t780-dock: two files wide at least, a single file in the middle, the switch and the other versions out. Types pass; pictures and the pointer trial run as gh-52270517332.
  - The trial of iteration 8 passed whole after the repair of its own reading (gh-52269655374): both cards stand over the middle of the dock's icon, and the icon button showed its name.
- 2026-12-28T09:59Z preview: canvas kit/t780-dock: Dock: choose; Dock: the folder card with few files; Dock: the folder card
- 2026-12-28T09:59Z Iteration 9 is posted (head a8ec25f35), with the question whether the dock's look is settled.
  - gh-52270517332 is green: 23 pages drawn, the pointer trial passed whole. The card with one file is 242 wide over the middle of the dock's icon, and the file stands in the card's middle.
  - Seen in the pictures, light and dark: three, two, one and no files, and both folders open in the dock.
  - Not seen: the preview's own window.
- 2026-12-28T10:03Z The owner on iteration 9, in their words:
  - "We might need to tweak the progress bar that appears on the folder, but pass that info to the agent working on the folders icons. For the work here we're done. Ship it."
  - Settled by it: the look of the dock. The bar on the folder goes to the icons agent, with T1907.
- 2026-12-28T10:04Z priority: cleared
- 2026-12-28T10:05Z The design as settled, for whoever builds the real dock. Branch kit/t780-dock at 4dbf553af, entries "Dock: choose", "Dock: what an icon can say", "Dock: the folder card" (three pages), "Dock: over every wallpaper".
  - Said by the owner: "Give apps a little more space to breathe, also, make sure padding is same above and under"; "We need to support auto-hiding dock"; the name over an icon stays the app's name while it opens (2026-12-26); "Bigger docker is better"; "The list view is good: using a standard menu is the right call" (2026-12-27); the folder card's remarks of 2026-12-28, each logged above; "For the work here we're done. Ship it."
  - Sizes at 48: 12 between tiles and on every side, corner 23, 8 to the screen's edge. At 40: 10, 10, 19, 8.
  - Always there keeps 88 points of a zoomed window's height at 48, 76 at 40. Hidden, it comes when the pointer reaches the bottom edge, and goes 300 ms after the pointer left.
  - An app that has not opened after 10 seconds, or does not answer, gets the veil with a spinner; the spinner stops after 10 seconds.
  - The folder card: tiles of 112, two to four a line, 8 round them; the title 16 from the side; the button 10 from the top, the side and the list; the list 408 high at most; a window's corner; a single file in the middle.
  - Never judged by the owner, my picks: one dot under a running app, no change on a second press of the app in front, a minimized window's own picture at the end of the dock.
  - Still open elsewhere: the folder icons and the bar on them (T1907), the Settings icon (T2310), the way a window travels (T1941).
- 2026-12-28T10:11Z Made ready to land: 4dbf553af on kit/t780-dock, with main merged in.
  - Three files broke the rules for components and one the list of motions; repaired with no change of look. The dock's 30 pictures are the same as the owner's version, but for the turning spinner (52 pixels, by 4 of 255 at most).
  - The pointer trial passes whole on it (gh-52272210416). The framework's full run is under way.
  - The bar of a download on the folder went to the icons agent, in the owner's words (T1907).
- 2026-12-28T10:26Z The full run (52272208146) found what a round does not check; none of it changes the look.
  - First frames: the cards drawn in the page played an opening card's entrance, and three entries that move on purpose did not say so. Repaired.
  - Picture checks: the drawn menu bar's words were taken for labels of the dock, and a hidden dock for content cut off. Repaired by naming the drawn screen and its bar.
  - Three readings are false and are listed with their reasons: the shaded gear of Settings, a button under a zoomed window, and a button's fill in dark read as a focus ring.
  - One failure is not of this branch, as far as I can see: the part app-size (T2309). I compare it with main's own run.
- 2026-12-28T10:45Z started
- 2026-12-28T10:45Z Resumed after a pause.
  - The first frames of the dock's entries are right now: 13 of 13, and the pointer trial passed whole (gh-52275388089, on 58d561ef3).
  - The picture checks were tried on that job's pages with the new names written in: 131 failures before, none after.
  - Started on a9fc96073: the job with the picture checks, and the framework's full run.
  - The app-size failure of the last full run is not explained: main's own run on 58f22078d passed it, and this branch changes nothing that it reads. The new run tells whether it comes again.
- 2026-12-28T11:05Z Ready to land: a9fc96073 on kit/t780-dock. The coordinator has it, with the build plan of the real dock in nine pieces.
  - The whole kit run is green on arm64 (52278649980). The job with first frames, picture checks and pointer trial is green too (gh-52278644759).
  - The dock's 30 pictures are those the owner approved, but for the turning spinner.
  - app-size failed once on 4dbf553af and passed in this run; its cause was not looked for.
  - Not checked: the preview's own window, a real graphics card, x86_64, macOS.
  - Nothing of the real dock is built before the coordinator's word on the plan.
- 2026-12-28T11:05Z checked: A design round with the owner from the prototype: size, material, what a press and a second press do, the mark of a running app, whether it hides, where a minimized window goes
- 2026-12-28T12:46Z Waiting for the coordinator since 11:05Z: whether `a9fc96073` lands as it is, and the order of the real dock's pieces and who builds each.
  - Nothing runs meanwhile. The branch is pushed and clean, and not on `main` yet.
  - The real dock is not started: that waits for the coordinator's word.
- 2026-12-28T12:47Z Handed over: `kit/t780-dock` at `a9fc96073`, pushed, green, not on `main` yet. No job is running.
  - Left: land it; take the hand-written bar numbers off the folder card once T2336 is on `main`; the folder icons and their bar come from T1907.
  - Then the real dock, not started: its plan in nine pieces is with the coordinator, whose word on the order it waits for.
- 2026-12-28T12:47Z Ruling on the nine pieces of the real dock: the order is right.
  - t061-frost's: piece 1 (a piece's file names the surfaces that reserve room; the start waits for all), piece 2 (kit/apps/shell-dock; takes AppIcon from T2330), then 4, 8 and 9
  - The compositor's: 3 (the list of windows by number, on the dock's own feed alone; both outside readers), 5 (minimizing with a plain fade), 6, 7; after T828 and T1941
  - The dock does not come over a full screen window. The button to minimize is live only while a dock runs. The switcher brings back an app's last window
  - Which desktop a minimized window returns to: as the classic Mac does (D63); my lean is the one it was minimized on
  - The prototype (kit/t780-dock a9fc96073) lands with the next kit build, after a look at its three new exceptions in checks.mjs
- 2026-12-28T12:56Z started
- 2026-12-28T13:03Z The real dock has begun, on the coordinator's word. Piece 1, room for several surfaces, is written: kit/t780-room at e24c630e2.
  - A piece's file names its surfaces that keep space (`zones`), from the app's declaration (`reservingSurfaces`), and the session's start waits for the space of each.
  - `reserves = yes` stays as it is: the image's elements and tests read that line at the version they pin.
  - Under way: three hosted jobs (the compositor's checks, the faults put back, the desktop's program as it starts). Meanwhile the page on piece 2.
- 2026-12-28T13:06Z The page on piece 2 (the row) is with the coordinator, before any code of it.
  - Two things wait for the coordinator's word: how the hook of T662 (kit/t662-hook, one commit, b36e16017) comes to the row's branch, as it is not on main; and a small word in the compositor so that the Apps button opens the launcher, which the plan had missed.
  - Piece 1's three hosted jobs still run.
- 2026-12-28T13:07Z The coordinator said yes to the page on piece 2 (the row), with these terms:
  - The hook of T662 comes to kit/t780-row as the one commit b36e16017, and its first run against the real feed belongs to this piece.
  - The word that opens the launcher from the Apps button is built here, as a commit of its own, under the same rule as the word to lock: once for a press on one of the piece's own surfaces.
  - A press on a running app that only its command line reaches does not bring its window forward until piece 3.
  - The row is drawn from what the feed says and never guesses: when the feed is gone, the kept apps stay and the dots go.
  - Before anything goes to the owner, the coordinator gets one sheet of pictures (both sizes, light and dark, beside the prototype), and one picture of the dock with the development strip, with the area left for windows.
- 2026-12-28T13:11Z Piece 1, on kit/t780-room: the compositor's checks are green and both faults were seen (hosted, arm64, on e24c630e2).
  - Clean (gh-52300669751): clippy, 517 unit tests, 86 checks of the steps session_ready and pieces on both renderers, none failed.
  - Faults (gh-52300699131): a start that goes on at the first space, and one that counts any space, each turn the new checks red.
  - Now at 6aad6a815, with main merged in and the step's measured time. The desktop's program as it starts is still being checked.
  - Piece 2, on kit/t780-row: the hook of T662 is in (48 plain tests pass), and the word that opens the launcher for a press is written (5df2a98dd); its two hosted jobs run.
- 2026-12-28T13:19Z In the 59th build (kit/joint-59a); both whole runs started.
- 2026-12-28T13:24Z Piece 2, the row: written and pushed on `kit/t780-row` (fa3c4a42f); its checks run now, nothing is judged yet.
  - `kit/t2330-app-icon` is merged in at 35a49b036, for the one app icon control.
  - The launcher's word for a press is checked: 649 checks of nine steps on both renderers, 0 failed; with the rule taken out, the checks without a press turn red, and one of the lock's own.
  - 18 plain tests of the dock, each seen red for a fault.
- 2026-12-28T13:26Z Jobs running for the row (fa3c4a42f): the dock's own part with the launcher, switcher, column and notices; the desktop's other parts and the menus; pictures, one of them with the development strip.
  - After them: 18 faults, each to be seen by the check that names it. f9b66d59b is pushed on top (arranging elements from Row and Column, the states page).
- 2026-12-28T13:27Z More apps than fit (the coordinator: yes): on a screen 1280 points wide the tiles are 48 points up to 19 apps, and shrink from the 20th on; at 30 apps they are 32 points, and never under 16, which is reached at 59 apps. More than 61 do not fit.
  - With the small size, 40 points hold up to 23 apps. The room kept at the screen's bottom does not change.
  - A dock that hides will count as in at its first commit, by the compositor: the coordinator's yes, for piece 8.
  - Piece 1's kit job was red by the new check's own fault: that case had no stand-in for systemctl, so the compositor ended before READY=1. Repaired and run again; the launcher's and the desktop program's parts passed in it.
- 2026-12-28T13:40Z Piece 1 is proven: the session's start waits for the menu bar's room (green, READY=1 after 155 ms), and with a wrong name it waits to its 2 s limit and names the surface (red).
  - The row has main with the 58th in it: c51926762. Its first run in a session: 20 checks passed, 2 red, and it stopped at a slip of the check; repaired, running again.
  - Open: the launcher at another scale was red beside the dock, once; compared with and without the dock now.
  - Not finished, for a person to know: a press on another maker's app that runs behind and is reached only by its command line does nothing until piece 3.
- 2026-12-28T13:44Z The desktop's other parts on the older head (gh-52304165690): everything passed but two checks, both the check's own.
  - `session-start.desktop` is the one repaired since (piece 1), and the menu bar's check pressed Lock Screen without saying on which surface, now that two are shown; repaired in d591e7c23. Its own job is gh-52307569116.
- 2026-12-28T13:44Z On main with the 59th build (dee5decaf).
- 2026-12-28T13:53Z The row's own check, first whole reading (gh-52306777966, on c51926762): 24 passed, 2 red, then it stopped. Repaired in 1e4757888, which runs now with 22 faults.
  - A real fault: a press on another maker's app that runs behind took the keyboard from the window in front, for up to 5 s by the compositor's code. The shell now asks for the press's token only once a running app is known to come (bcbbcacb8). Seen by the check as nobody having the keyboard; the repair is not proven yet.
  - The bar's hairline moved its contents by a point at scale 1, 13 for 12; it is an edge of its own now.
  - The compositor's steps after the merge with main are green (gh-52306933699): 646 checks, 0 failed. Pictures are made (gh-52306846960); with the development strip the windows' area is 651 points high of 800, 684 without.
  - Pieces 3 and 5 are T2390's.
- 2026-12-28T14:07Z Known in the 61st: launcher.right-at-another-scale is red with the dock (3 of 3 runs, green 3 of 3 without it), and the same was seen once in a trial without the dock.
  - What a person sees: at the launcher's key the panel comes a moment late. Its first picture is empty and see-through, so nothing wrong flashes. It was whole at the next look, 0.4 s later; by the log its next pictures come 35 and 65 ms after the key (software drawing).
  - Where: only on a screen lower than 680 points, the height the panel asks for. That is 1200x800 at 1.25 (640 points) in the check. At scale 1 it is right.
  - The test PC (2560x1440) is not touched: 1440 points at scale 1, 1152 at 1.25, 720 at 2.
  - Cause, not proven yet: the program leaves the compositor's answer about the size unread, about 450 ms in the logs, until something else wakes it. That is in the renderer, so the repair is not a small one for tonight.
- 2026-12-28T14:11Z The dock's check on 1e4757888: 30 of 30, clean, in three jobs (gh-52308992988, gh-52309013180, gh-52309035799). Faults put back: 19 of 22 seen red; not seen: front, first-size, silent.
  - The desktop's other parts on c51926762 (gh-52306904854): 565 passed, 0 red.
  - Found in the pictures: a right press on the dock shows no menu while an app opens (under 5 s after its press). The compositor drops the press as the keyboard goes back to a window.
  - Repair on kit/t780-row, 04da3fd3f, for the 62nd: the bar's rule for its next title's menu is one function now and holds here too. With a step in 'opening', a check in the dock's part, and the three gaps closed. Its jobs run: gh-52312204709, gh-52312239388, gh-52312267247, gh-52312297086.
- 2026-12-28T14:25Z Kit coordinator: on main in the 61st build (bf0ef2b07): the dock as the shell's own piece, with the space it reserves declared. It goes to the test computer with tonight's image.
  - Known: on a screen lower than 680 points the launcher's first picture comes a moment late.
- 2026-12-28T14:30Z The menu that a press takes away: proven, and on a branch of its own for the 63rd.
  - On fec111f9d the compositor's job passed 858 with 0 failed (gh-52312865130), with both faults seen red (gh-52312899012). The dock's check passed 32 of 32 (gh-52312942688).
  - Of the check's three gaps, front and first-size are seen red now; the name beside the menu (silent) was not (gh-52312983372). The check looked too late, and looks at the menu's first frame now.
  - The branch for the 63rd is kit/t780-menu, the 62nd plus this change. Its own jobs run: gh-52315493516, gh-52315512561, gh-52315544178.
  - A mistake of mine: kit/t780-row at 4e377101a holds a merge that would take back 20 commits of main. It is not to be merged past fec111f9d until I repair it, once the 62nd is on main.
