---
id: T1907
title: Folder icons in the style of the app icons, for the dock and Files
status: in-progress
owner: t224-icons
area: kit
created: 2026-12-27
updated: 2026-12-28T17:46Z
blocked: Waits for two tasks of others, as the coordinator wrote at 16:05Z: T774 (the dock's folders, for the 65th build) and T1126 (Files, Apps). It closes when both are on main. Nothing is left to do here before that.
parent: T1128
preview: canvas kit/t1907-folder-icons: Folder icons: 1 Pressed in; Folder icons: 2 Cut out; Folder icons: 3 Small, in the corner; Folder icons: a download under way; Folder icons: the height beside app icons; Folder icons: every accent
---

## Goal

A folder looks like one of our icons, wherever it is shown: in the dock, in Files, and wherever Files' pictures are used.

The owner, 2026-12-27, on the dock's second look (T780): "I don't like the folder icon itself. Get the Astra agent that worked on app icons to work on a folder icon to use in dock and in Files app (with special versions for documents, downloads, projects)."

- So it is one folder for both places, drawn in the richer way of the app icons (T224), and not in the line style of the four folders shown in T1128.
- Three folders get a version of their own: Documents, Downloads and Projects. What makes them different must hold at small sizes too.
- The kinds of file (text, picture, archive and the others) stay as T1128 has them.

The dock has two stand-ins until then.

## Choice

Which style of sign do you want on the folder icons?

The folder is now almost as tall as an app icon and takes the accent color, our yellow. Documents, Downloads and Projects each carry a plain sign: lines of text, an arrow, angle brackets. Open Preview shows them in the dock, in a list and as large icons.

The three versions differ only in how the sign is drawn. I would take the first: it is the quietest, and the easiest to read in a list.

While something downloads, the bar now sits higher, under the arrow. The page "a download under way" also shows it in place of the arrow. If you prefer that, add a note to your choice.

1. Pressed into the folder
2. Cut out, white
3. Small, in the corner
4. Not yet, see my note

Lean: 1

## Answer

- 2026-12-28T13:22Z option 1: Pressed into the folder

## Thread

- 2026-12-27T02:29Z agent, iteration 1: The folder in the style of the app icons, plain and for Documents, Downloads and Projects, drawn with Astra (Open Preview).
  - Four pages to switch between, each with the dock over every wallpaper, a list, the large icons and every size
  - 1 Front tab: the front carries the tab, and a sheet of paper shows behind it. It is there in sky blue, with a color for each kind, and in green
  - 2 Pocket: the page, the arrow or the hammer stands inside, behind a low front
  - not final: the gray file icons beside the folders, and the marks at the smallest size (16)
  - your turn, two questions. Which shape? I would take 1
  - and one color for all, or one for each kind? I would take one color: the mark already tells the kind, and a person may one day want to give a folder a color of their own
- 2026-12-28T06:24Z agent: Open Preview is up to date today: the same four pages and the same drawings, in the newest canvas.
- 2026-12-28T10:09Z agent, iteration 2: The bar of a download on the folder, which you named in the dock's task. Today's hangs over the folder's lower edge, most of all at the dock's small size.
  - Open Preview has a new page, "Folder icons: a download under way". It shows today's bar and three others, at four points of a download.
  - 1, On the front: a thin bar with a dark track, inside the folder. My pick.
  - 2, On the front, light: the same with a light track. Calmer, but a download that is nearly finished looks finished.
  - 3, Along the foot: the folder's whole lower edge fills up. The easiest to see, and the heaviest.
  - All three fit every folder of the round, so this does not hang on which folder you choose.
  - Seen in pictures, light and dark; not in the live dock.
  - Your turn: which bar, or is something else wrong with today's?
- 2026-12-28T12:38Z owner: - Front tab design works.
  - Not sure I love the blue. Let's try with the accent.
  - The specialized icons are childish, we need something more mature.
  - Height might be too low vs app icons.
  - Placement of the download bar is bad (too low vs folder) Maybe helped if the folder is taller.
- 2026-12-28T12:56Z agent, state: read your answer; drawing a taller front-tab folder in the accent, with quieter marks and the download bar placed anew
- 2026-12-28T13:08Z agent, state: the next iteration is drawn; the coordinator looks at it first
- 2026-12-28T13:10Z agent, iteration 3: The folder is taller, in the accent, with quieter signs, and the download bar now sits higher, inside the folder.
  - Look at pages 1 to 3 for the signs, then at "a download under way" for the bar
  - In dark mode the folder keeps the same yellow: the accent's darker dark-mode shade made it brown
- 2026-12-28T13:21Z owner: Much better.
  - Ok for the pressed in look.
  - Download: under the arrow.
  - Let's try also building an icon set for file types, because now it's jaring next to the lucide outlines.
- 2026-12-28T13:22Z agent, state: read it: pressed in, with the bar under the arrow. The icons for file types go to the coordinator now, as the next piece of work

## Done when

- [ ] Astra has drawn a folder in the style of our app icons, and with it the versions for Documents, Downloads and Projects; several ideas, looked at by the icons agent and corrected
- [ ] Each reads at 16, 40, 48, 64 and 96 points, in light and dark, beside our app icons and over every wallpaper; the versions are told apart at 16 too, or the page says from which size on
- [ ] The owner has seen them in the real places, the dock and Files' list and grid, and has chosen
- [ ] The chosen set is in kit/design with its rules, and the dock and Files draw it

## Log

- 2026-12-27T02:04Z started
- 2026-12-27T02:04Z Started. T1128's question about the four line folders is taken back in its thread; its branch stays.
  - the plan: a self-contained brief to the outside drawing harness (Astra) for five different ideas of a folder in the app icons' material; then choose, correct, and draw Documents, Downloads and Projects for the best two or three
  - judged in our own renderer at 16, 40, 48, 64 and 96, light and dark, selected, in the dock over every wallpaper
- 2026-12-27T02:06Z The brief is with Astra: five ideas, each with the plain folder and the three special ones.
  - the ideas: two slabs of color; a white front on a colored back; a folder that holds things above its front; one slab with the mark cut through; and one of its own
  - the dock's needs are in it: the app tile's width, and the lowest fifth of the front free on Downloads for the progress bar
- 2026-12-27T02:14Z A first look at Astra's five ideas while it still works on them, in our own renderer beside the app icons on six wallpapers.
  - the material is right: they stand beside the app icons, where the stand-ins looked flat
  - strongest so far: a folder whose front cover forms the tab, with white paper seen behind it; then two slabs of color with a raised white mark
  - weak so far: a white front reads as a picture frame, and the hammer for Projects is lumpy; three building blocks read better
  - the round's entry is written (dock over every wallpaper, list at 16, grid, all sizes) on kit/t1907-folder-icons, not pushed yet
- 2026-12-27T02:27Z Three ideas are drawn and with the coordinator, each with the plain folder, Documents, Downloads and Projects. Nothing is before the owner yet.
  - 1, front tab: the front cover carries the tab, with a white sheet behind its shoulder. Astra's idea, redrawn; the icons agent and Astra both pick it
  - 2, two slabs: a deep back and a whole front before it
  - 3, pocket: a low front, with the page, the arrow or the hammer standing in it
  - left out of Astra's five: a white front, which reads as a picture frame, and a slab with cuts, which is fussy
  - the straight edges are on a grid that falls on whole pixels at 16, 48, 64 and 96, so the outline is sharp at scale 1
  - at 16 the four are told apart in all three, on white, black, yellow and blue; the page and the hammer name themselves from 40 on
  - color: sky blue, compared with five other hues of our table; it holds on both selections and repeats no app beside it. Blue folders are common elsewhere, which is raised with the coordinator
  - looked at off screen: the dock's material over six wallpapers, a list, a grid and all sizes, light and dark. Not looked at: Linux, the live dock, the real Files
- 2026-12-27T02:27Z blocked: the coordinator's look at the three ideas, before they go to the owner
- 2026-12-27T02:29Z preview: canvas kit/t1907-folder-icons: Folder icons: 1 Front tab; Folder icons: 1 Front tab, a color for each kind; Folder icons: 1 Front tab, green; Folder icons: 2 Pocket
- 2026-12-27T02:29Z unblocked
- 2026-12-27T02:29Z The coordinator looked at the three ideas, and the owner has them now as iteration 1, with the coordinator's changes.
  - two slabs is left out: in blue it comes closest to a known system's folder, and it says the least
  - the color is shown as a choice: front tab in sky blue, with a hue for each kind (Documents orange, Downloads green, Projects violet), and in green
  - a page for each look on kit/t1907-folder-icons (842ea90f6), set as this task's preview
  - looked at off screen, each page in light and dark; types check. Not looked at: the preview's own window, Linux, the live dock, the real Files
  - the files go to the dock's round after the owner's answer on the shape
- 2026-12-27T03:31Z The owner knows that a richer folder is coming (T775's thread, 2026-12-27T03:30Z): "The 1 line folder is the best for now. We have another agent working on a richer icon."
  - that is no answer to iteration 1 here: the shape and the color are still open
- 2026-12-28T06:22Z asked: The new folder icon you asked for is drawn, in the style of the app icons, with its own versions for Documents, Downloads and Projects. It has been ready since yesterday, but it stood here without a question, so you could not know. Open Preview shows four pages. Each has the dock over every wallpaper, a list, large icons and every size. - 1, front tab: the front of the folder carries the tab, and a sheet of paper shows behind it. It is there in sky blue, in green, and with a color for each kind (Documents orange, Downloads green, Projects violet). - 2, pocket: the page, the arrow or the hammer stands inside, behind a low front. I would take the front tab, in one color for all. The mark already tells the kind, and you may one day want to give a folder a color of your own. Once you choose, it goes into the dock and into Files. (1: Front tab, all in sky blue; 2: Front tab, a color for each kind; 3: Front tab, all in green; 4: Pocket; 5: Not yet, see my note)
- 2026-12-28T06:24Z preview: canvas kit/t1907-folder-icons: Folder icons: 1 Front tab; Folder icons: 1 Front tab, a color for each kind; Folder icons: 1 Front tab, green; Folder icons: 2 Pocket
- 2026-12-28T06:24Z Main is merged into kit/t1907-folder-icons (d1b9b4846), so that Open Preview has today's canvas: with four pages it needed main's menu of pages (T1616).
  - the four pages draw off screen in light and dark, looked at one by one; the drawings are unchanged; types check
  - main's native module fits, so Open Preview compiles nothing
  - not looked at: the preview's own window
- 2026-12-28T10:04Z The progress bar on a folder in the dock comes to this task. The owner, 2026-12-28, in T780's thread: "We might need to tweak the progress bar that appears on the folder, but pass that info to the agent working on the folders icons. For the work here we're done. Ship it."
  - they did not say what is wrong with it; I draw it on the new folders, today's bar beside a few others
  - the dock's file (dockFolderFace.tsx) changes only once kit/t780-dock is on main
- 2026-12-28T10:06Z The download's bar, drawn on the new folders: kit/t1907-folder-icons at 6dd141f6d, entry "Folder icons: a download under way". With the coordinator for a look first.
  - today's bar covers the folder's lower edge and hangs about 2 points below it at the dock's small size; that is my reading, the owner did not say what is wrong
  - 1 On the front (my choice): 3 points high, inside the front, clear of the arrow's tip at 48 and 40
  - 2 On the front, light: the same with a light track; a nearly finished download is harder to tell
  - 3 Along the foot: the front's whole lower edge fills up; heavier
  - types pass and the five entries draw off screen; the bar was looked at on Front tab, green and Pocket. Not seen: the preview's own window, the live dock, Linux
- 2026-12-28T10:09Z preview: canvas kit/t1907-folder-icons: Folder icons: 1 Front tab; Folder icons: 1 Front tab, a color for each kind; Folder icons: 1 Front tab, green; Folder icons: 2 Pocket; Folder icons: a download under way
- 2026-12-28T10:09Z reworded: Which folder icon do you want, and which bar for a download on it? The folder is drawn in the style of the app icons, with its own versions for Documents, Downloads and Projects. Open Preview has four pages of it: the dock over every wallpaper, a list, large icons and every size. - Front tab: the front of the folder carries the tab, and a sheet of paper shows behind it. In sky blue, in green, or with a color for each kind (Documents orange, Downloads green, Projects violet). - Pocket: the page, the arrow or the hammer stands inside, behind a low front. I would take the front tab, in one color for all. The mark already tells the kind, and you may one day want to give a folder a color of your own. New, from what you said in the dock's task: a fifth page with the bar of a download, today's beside three others. I would take the first, On the front. It goes in with the folder you choose, unless your note names another. Once you choose, both go into the dock, and the folder into Files. (1: Front tab, all in sky blue; 2: Front tab, a color for each kind; 3: Front tab, all in green; 4: Pocket; 5: Not yet, see my note)
- 2026-12-28T12:38Z answered: option 5 (Not yet, see my note)
- 2026-12-28T13:08Z preview: canvas kit/t1907-folder-icons: Folder icons: 1 Pressed in; Folder icons: 2 Cut out; Folder icons: 3 Small, in the corner; Folder icons: a download under way; Folder icons: the height beside app icons; Folder icons: every accent
- 2026-12-28T13:08Z Settled by the owner on 2026-12-28 (12:38Z): "Front tab design works." The rest of that answer is open again, and the next iteration is drawn from it.
  - the owner's other remarks: "Not sure I love the blue. Let's try with the accent."; "The specialized icons are childish, we need something more mature."; "Height might be too low vs app icons."; "Placement of the download bar is bad (too low vs folder) Maybe helped if the folder is taller."
  - the pocket, the green, a color for each kind and the old bars are gone from the branch; they stay in its history
- 2026-12-28T13:08Z The third iteration is drawn: kit/t1907-folder-icons at 45d7ed453, six pages. With the coordinator for a look first; not posted to the owner.
  - taller: 14 of the app tile's 16 rows, where it was 12. Measured on the drawn pixels at 16, 40, 48, 64 and 96: 87 to 89% of an app icon's height, before 75%; 88% of its area, before 75%
  - in the accent: every tone is made from the accent by one rule. Tried with our yellow and eight other hues
  - the marks are plain signs with one stroke: lines of text, an arrow, angle brackets. Three ways: pressed in (my pick), cut out, small in the corner
  - the bar is a groove in the front, as far from the folder's foot as from its sides; under the arrow (my pick) or in the arrow's place
  - types pass, and the pages draw off screen in light and dark. Not seen: the preview's own window, the live dock, the real Files, Linux
- 2026-12-28T13:08Z blocked: the coordinator's look at the third iteration, before it goes to the owner
- 2026-12-28T13:10Z unblocked: The coordinator looked at the third iteration and said yes to posting it
- 2026-12-28T13:10Z asked: Which style of sign do you want on the folder icons? The folder is now almost as tall as an app icon and takes the accent color, our yellow. Documents, Downloads and Projects each carry a plain sign: lines of text, an arrow, angle brackets. Open Preview shows them in the dock, in a list and as large icons. The three versions differ only in how the sign is drawn. I would take the first: it is the quietest, and the easiest to read in a list. While something downloads, the bar now sits higher, under the arrow. The page "a download under way" also shows it in place of the arrow. If you prefer that, add a note to your choice. (1: Pressed into the folder; 2: Cut out, white; 3: Small, in the corner; 4: Not yet, see my note)
- 2026-12-28T13:10Z Iteration 3 is with the owner, with the coordinator's yes and its wording: which sign, with the bar under the arrow.
  - open before the final drawing: the folder compared with public folder icons (rule 12 of kit/design/app-icons.md)
  - the eight accents besides our yellow are trial values; which ones a person is offered is open (T1530)
- 2026-12-28T13:12Z Looked up, as rule 12 of kit/design/app-icons.md asks: the plain folder and its three signs beside eleven public folder sets. A look, not a trademark search.
  - nearest: the yellow folder of a widely used desktop system. The same color family, a tab at the left, a strip of white paper, and signs in a deeper tone of the folder
  - what differs: our tab belongs to the front, the paper shows to the right of the tab, the yellow is deeper, and the folder has a thick foot
  - signs pressed in, tone on tone, are common: two other systems do it. Our three shapes are not theirs: they use a page, an arrow in a ring and a hammer
  - not seen: that system's own Documents and Downloads folders, and phone and web file apps
  - no change to the drawing; it is with the coordinator
- 2026-12-28T13:22Z answered: option 1 (Pressed into the folder)
- 2026-12-28T13:22Z Settled by the owner on 2026-12-28 (13:21Z, and option 1 of the question at 13:22Z): "Much better. Ok for the pressed in look. Download: under the arrow."
  - so the folder's design is right: front tab, 14 rows high, in the accent, signs pressed in, the bar as a groove under the arrow
  - new in the same message: "Let's try also building an icon set for file types, because now it's jaring next to the lucide outlines." This task's goal leaves the kinds of file as T1128 has them, so it goes to the coordinator
- 2026-12-28T13:22Z The design is frozen, and what follows holds these values (kit/t1907-folder-icons at 45d7ed453, entry "Folder icons: 1 Pressed in", and "Folder icons: a download under way", bar 1).
  - grid: a sixteenth of an app's tile; the folder takes 14 of 16 rows and the tile's whole width, the tab is on the front
  - colors: every tone is made from the accent by one rule in OKLCH; in dark the folder keeps the light theme's accent
  - signs: lines of text, an arrow, angle brackets; one stroke, a sixteenth wide, pressed into the middle of the front; a drawing of their own at 16
  - bar: a groove in the front filled with white, one sixteenth high, its top at the 12th, two sixteenths in from each side; the arrow moves up for it
  - on a selected row in the accent the folder is pale
  - next, from the coordinator: the drawing and its rules into kit/design, and one component in the library for the dock (T780) and Files (T775), written like AppIcon (T2330). Its props go to the coordinator first
- 2026-12-28T13:23Z The component's props are with the coordinator: <FolderIcon kind size progress isSelected label>, with size meaning what it means for AppIcon.
  - found: rows of Table and List and items of the icon grid take a glyph in one ink or decoded pixels with a thumbnail's frame, never an element. So the dock can use the component at once; Files' views need a piece of their own, which T1128's file icons need too
  - the person's accent cannot be read by an app yet (T1530); the library keeps our yellow in one place until then
- 2026-12-28T13:28Z The component is agreed: <FolderIcon kind size progress isSelected label>, without kind for an ordinary folder. Written on kit/t1907-folder-icon, from main.
  - its drawing is the approved one: 288 drawings (four folders, small and regular, selected, with a bar, nine accents) compared with kit/t1907-folder-icons, none differs
  - the dock's agent (T780) and the rows' agent (T2386) have the name and how it is used
  - next: tests, the canvas entry, kit/design/folder-icons.md, one hosted job
- 2026-12-28T13:31Z The component is on kit/t1907-folder-icon at 9157c26a9, signed and pushed: FolderIcon, drawnIcons, kit/design/folder-icons.md, a canvas entry and a note of the change.
  - its picture is now 1.25 times its tile, so a whole number of pixels: the left edge at 48 and 40 was a half-toned pixel and is a clean step. The drawing itself is the approved one, in all 288 states compared
  - the accent comes from one hook (useIconAccent), which T1530 changes
  - types and the 217 plain tests of the library pass on a Mac; five faults put back, each caught by its test
  - looked at off screen, light and dark, scale 2. Hosted job gh-52305418115 runs all plain tests and draws the entry on Linux
  - not seen: the live dock and Files; that is T780's and T2386's to join
- 2026-12-28T13:38Z The hosted job is green at 9157c26a9 (run 52305418115, Linux arm64); the whole kit run is started (run 52306588105).
  - The job ran every package's tests, then drew the component's page at scale 1 and 2, light and dark.
  - I looked at two of its four pictures, light at scale 1 and dark at scale 2: the folders, the download's bar and the selected row are as approved.
  - The record of what the packages export needs no change.
- 2026-12-28T13:49Z The whole run 52306588105 was stopped by the coordinator, to free runners, before it had a result. The component (9157c26a9) is in the 61st build, whose run is its whole run too.
- 2026-12-28T14:25Z Kit coordinator: on main in the 61st build (9b130f5b7): the folders in the owner's look, drawn by the library.
- 2026-12-28T16:05Z Kit coordinator: the look and the library's control are done. What is left is drawn by others' tasks: the dock's folders (T774, for the 65th build) and Files (T1126, Apps). This one closes when both are on main.
- 2026-12-28T16:06Z Nothing is left for me to do here. I compared main with my commits: the folder's drawing, its colors and its rules are there, and what differs came later with T2386.
  - For the coordinator, to close it: the 'Done when' list is unticked. Its first item names Astra as the one who drew, and the approved third round is mine. Its third asks for the real places, which I have seen only as mock-ups.
  - The two worktrees of this task can go once it is closed; the folders tool keeps them until then.
- 2026-12-28T17:46Z blocked: Waits for two tasks of others, as the coordinator wrote at 16:05Z: T774 (the dock's folders, for the 65th build) and T1126 (Files, Apps). It closes when both are on main. Nothing is left to do here before that.
