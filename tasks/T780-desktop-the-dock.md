---
id: T780
title: Desktop: the dock
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-28T08:53Z
preview: canvas kit/t780-dock: Dock: choose; Dock: the folder card; Dock: the folder card, scrolled down and empty; Dock: over every wallpaper; Dock: what an icon can say
priority: high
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

## Done when

- [ ] A design round with the owner from the prototype: size, material, what a press and a second press do, the mark of a running app, whether it hides, where a minimized window goes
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
