---
id: T1128
title: Icons: folders and kinds of file, drawn with more detail at the sizes Files shows them
status: in-progress
owner: t224-icons
area: kit
created: 2026-12-24
updated: 2026-12-31T06:59Z
waiting: the owner
parent: T775
preview: canvas kit/t1128-kinds: File icons: in a list
---

## Goal

The owner, 2026-12-24, on Files' views (T775): "Also, I think we'll need more detailed icons for folders and files. Can you get astra to draw a set a various sizes, vaguely consistent with the lucide style."

One set for the whole desktop: Files, its dialogs, Quick Look and the dock's folders.

- Kinds, first: folder, a plain file, image, archive, text, PDF. Text and PDF share one drawing today.
- Then, where they come out well: app, audio, video, sheet, slides, code.
- Sizes: 16 in the rows of the list and the columns, 64 in the columns' detail, 96 in the grid. A drawing for each size, not one stretched: more detail as it grows.
- Colors: a folder has the accent; a document has a quiet color, and the ink of its row when it is selected.

Apps puts them in Files' real views and judges them there (T1126). The round with the owner stays in T775's thread.

## Choice

Which color should the signs on the new file icons have?

The icons are white sheets of paper with one sign for the kind of file, made to stand beside the new folders. Open Preview shows all three.

I would take gray: the folders stay the only color in the window, and the signs still tell the files apart.

1. Gray
2. The folder's color
3. A color for each kind

Lean: 1

## Answer

- 2026-12-31T01:45Z option 3: A color for each kind; Provided some feedback.

## Thread

- 2026-12-26T11:49Z agent, iteration 1: Four options for the folder, beside the documents you have already seen (Open Preview).
  - 1 Line and 2 Pale front are drawn like the documents. 3 and 4 are in color, with paper inside: one sheet, or two.
  - look first at the small list in each option: that is the size you will see most. There, 3 and 4 are the same drawing, since paper does not fit at that size
  - the Accent control switches between yellow and blue; the light and dark switch is worth a try too
  - 3 and 4 need our icons to hold more than one color, which is a small addition
  - I would take 4: it has the most detail, and it keeps its parts when selected
  - your turn: which one, or what to change
- 2026-12-27T02:03Z agent: No need to choose here any more: the folder now comes with T1907, in the style of our app icons, and the kinds of file stay as they are. Thank you!
- 2026-12-28T13:41Z agent, iteration 2: Icons for ten kinds of file, made to stand beside the new folders: a white sheet of paper with one pressed-in sign.
  - Open Preview has three pages. The sheets are the same on all three; only the color of the signs differs.
  - 1, Gray signs: the folders stay the only color in the window. My pick.
  - 2, Signs in the accent: the signs have the folder's own color.
  - 3, A color for each kind: red for PDF, green for a spreadsheet, and so on. The quickest to scan, and the most colorful.
  - Each page shows a small list, large icons, and every size beside two app icons and a folder. A press selects another file.
  - Look at the small list first. At that size PDF is only a band across the sheet, since the letters do not fit.
  - Seen in pictures, light and dark, with made-up files; not yet in the Files app.
  - Your turn: which color for the signs, or what to change in the drawings?
- 2026-12-31T01:45Z owner: Color for each kind looks good. I would try that and then depending on how it feels to use I'll tweak further. Good start!
  - For icons in the small list, I think the icons could be a little bit bigger (take more of the item height).
  - For icons in the small list:
  - When a folder is selected, there's a weird shadow artifact that shows up.
  - When a file is selected, it has a weird outline. Probably same cause.
- 2026-12-31T01:46Z agent, state: A color for each kind, then. Making the icons bigger in the small list, and finding out what draws the shadow and the outline on a selected row.
- 2026-12-31T01:59Z agent, iteration 3: Every kind has its color, the icons in the small list are bigger, and the shadow and the outline on a selected row are gone.
  - You were right, it was the same cause: both drawings had dark edges made for a white background, and they showed on the yellow. On a selected row the icons now have no dark edge.
  - The icons are 20 pt in a 24 pt row; they were 16. The names in the list did not move.
  - In Columns, a name now sits as far from its icon as in the list.
  - Size and Drawing at the top show the other sizes, and today's drawing to compare.
  - Seen in pictures, light and dark, with made-up files; not yet in the Files app.
  - Your turn: is 20 the right size? If yes, I finish it and it goes into Files, for you to use and tweak.
- 2026-12-31T06:59Z agent: One question less: icons on a selected row were also asked about in T2740. That is closed, and this is the only place now.
  - In Open Preview, press a folder and then a file in the small list. The shadow at the folder and the outline at the file should be gone; the folder is drawn in pale tints on your yellow
  - If the folder is too pale for you there, say so: the other way is a darker shade of its own color, which stands out more
  - Your turn: do the selected rows look right, and is 20 the right size for the icons in the small list? They were 16. My pick: yes to both. Then it goes into Files, for you to use and tweak

## Done when

- [ ] A sheet with every kind at every size, on white, on a selected row and on dark, at scale 1 and 2, looked at by the coordinator, then by Apps in Files' three views
- [ ] The owner has said yes to the look, in T775's thread
- [ ] The drawings are in the icon library with their sources, one name a kind, the right drawing chosen by size, and today's controls unchanged until then
- [ ] What they cost: the library's size, and a grid of 200 icons' first frame

## Log

- 2026-12-24T00:11Z started
- 2026-12-24T00:11Z Started. First: what Files draws today, how the icon library draws at each size and which colors it takes; then the brief for the outside drawing harness.
- 2026-12-24T00:16Z The brief is with the outside drawing harness (Astra), which is drawing now: six kinds, three sizes, three takes (solid tones; line and tint; cut shapes).
  - one ink at three strengths, so that the accent, dark and a selected row come from the tokens; our icon element already draws one ink at two strengths
  - the sheet is ready and draws in our own renderer, off screen: rows at 16 at rest and selected, tiles at 64 and 96, a selected tile, light and dark
  - today's icons on it, to compare with: at 96 they are flat gray slabs, and text and PDF are one drawing
- 2026-12-24T00:38Z Astra drew three takes of the six kinds at 16, 64 and 96. None went on as drawn: I kept two families, corrected them and chose "line", an outline with a pale fill.
  - Corrected: the folder's front is solid with a sheet of paper behind it, the zip is on the page's middle, the image at 16 has a landscape of its own on whole pixels, and no two layers of ink overlap (the gray is translucent, so an overlap showed darker).
  - It uses two strengths of one ink, full and 30%, which our icon element already draws.
  - At 16 a PDF has a solid band and a text has three lines; today they share one icon.
  - Seen in our renderer off screen, light, dark and selected, at scale 1 and 2. Not seen: Files' own views, Linux.
  - The sheet is with the coordinator. The other kinds (app, audio, video, sheet, slides, code) wait for a word on the look.
- 2026-12-24T00:44Z The coordinator approved the look ("line") and gave the first sheet to Apps for the trial in Files' views.
  - Three corrections to make: the folder's paper must be drawn, not a hole (or left out), the pages at 16 tried at 11 and 12 px wide, and the dog-ear may stay as it is.
  - Apps also has the drawings as glyph data for our icon element. Then the other kinds, the same way.
- 2026-12-24T00:49Z The three corrections are made, and the revised six are with the coordinator and Apps.
  - The folder's paper is a sheet with a line round it at 64 and 96; it reads on white, dark and selected with the same drawing.
  - The pages at 16 are 12 px wide, as today's; 10 looked light, and 11 sits half a pixel off the middle.
  - Apps found that List cannot tint or fill a row's icon (T1141): the coordinator's to give out.
  - Next: app, audio, video, sheet, slides and code.
- 2026-12-24T00:57Z All twelve kinds are drawn at 16, 64 and 96, and are with the coordinator: app, audio, video, sheet, slides and code joined the first six.
  - The six new ones are drawn by the icons agent on Astra's page, not by Astra.
  - Apps saw the revised six inside Files, beside thumbnails, and wants to keep the folder's sheet and the wider pages. It called the zip at 16 the least legible.
  - That zip is redrawn: four teeth two pixels wide and a square pull, clear of the fold.
  - Two weak points: code at 16 is soft, because its brackets are slanted, and app is close to a launcher's icon.
  - Not seen yet: the new kinds in Files, and any of it on Linux.
- 2026-12-24T01:00Z The coordinator looked at all twelve kinds and gave them to Apps for the trial.
  - Astra now draws the six new kinds too, from the settled page and the first six; the better drawing of each kind stays, and the owner's post says who drew which.
  - The app icon gets two more tries: a tile with one plain shape, and an empty window.
- 2026-12-24T01:10Z Astra drew the six new kinds too, and both sheets are with the coordinator, side by side.
  - Proposed: Astra's app (a window with our three controls), video (a film strip) and code; the icons agent's audio, sheet and slides, which are clearer at 16.
  - Apps confirms in Files that the redrawn zip at 16 reads clearly, and that the first app icon looked like the grid view's button.
  - Not seen yet: Astra's three in Files, and any of it on Linux.
- 2026-12-24T01:13Z The coordinator agreed with the choice after looking at both sheets, and gave it to Apps for the trial in Files.
  - Nine kinds are Astra's, six of them corrected by the icons agent; audio, sheet and slides are the icons agent's.
  - Now waiting for the owner, who sees them in Files' own views, in T775's thread.
  - After a yes: the drawings go into the icon library with their sources, one name a kind and the right drawing by size, and the library's size and the first frame of a grid of 200 icons are measured.
- 2026-12-24T01:13Z blocked: Waiting for the owner's word on the twelve drawings, shown in Files' own views in T775's thread. Apps is putting them there (T1126).
- 2026-12-24T01:15Z The owner can see the twelve drawings in Files now, in T775's fourth iteration.
  - The icons agent looked at them there: the grid in light, the list in dark, and Columns with the zip selected. They are sharp, with the right tones at rest and when selected.
  - Not seen: Linux.
  - In Columns a csv and an svg still show the plain page. Which file type gets which drawing is Apps' (T1126), and they have been told.
- 2026-12-26T11:15Z unblocked
- 2026-12-26T11:15Z The owner answered in T775's thread (2026-12-26T11:14Z). On these drawings, in their words:
  - "Not fully convinced by the new folder icon. Give me options. Work with astra if needed (when Astra is available again, send it a message and it will reply when up again)."
  - They said nothing against the kinds of file. So the folder alone is reopened, and the other drawings stay as they are.
  - Next: several folders that differ in idea, not in detail, each at 16, 64 and 96, shown beside the kinds of file.
  - The two other remarks of that message (padding in the columns, a border and round corners on images in the grid) are for Files' own agent.
- 2026-12-26T11:18Z Astra answers again, and draws six folders that differ in how they are built: a line with a pale fill like the documents, a pale front on a solid back, two solids with one gap, an open folder, a folder that holds sheets, and one idea of its own. Each at 16, 64 and 96.
  - What seems weak in the folder the owner saw: its front is one solid slab beside documents that are light outlines, its sheet reads as a second pocket, and selected it turns into a black block.
  - The icons agent draws a seventh, in real colors: a back in the accent's deep shade, a white sheet and a front in the accent. It leaves the one-ink rule, which was ours and not the owner's. It would need an icon with more than one color in the library.
  - All go on one sheet beside the settled documents: 96, 64 and 16, light, dark and selected. The coordinator sees it first.
- 2026-12-26T11:32Z Options for the folder are drawn and with the coordinator: four to show, from eight tried.
  - 1, line: one line and a pale fill, as the documents have. The closest to them, and the lightest.
  - 2, pale front: the back and its tab are solid, the front is pale. One ink too; the tab carries the color.
  - 3, color, one sheet: a back in the accent's deep shade, a white sheet, a front in the accent.
  - 4, color, two sheets: the same with two sheets, one written on, at 96 and 64. A row of the list has no room for them and shows 3's drawing.
  - 1 and 2 are Astra's drawings, unchanged. 3 and 4 are the icons agent's.
  - Left out: two solids with one gap (a black block when selected, as today's), an open folder (says that it is open), sheets in one ink (noise at 16) and a tab on the right (reads as a case with a handle at 16).
  - The icons agent recommends 4: it is the one that answers the wish for more detail, and it keeps its parts when selected. Its price is an icon with several colors, which the library cannot draw today, and documents that stay in one gray beside it.
  - Seen off screen in our renderer: light, dark and selected, at scale 1 and 2. Not seen: another accent than yellow, Files' own views, Linux.
- 2026-12-26T11:49Z preview: canvas kit/t1128-folders: Folder icon: four options
- 2026-12-26T11:49Z The four folder options are before the owner: an entry of their own on kit/t1128-folders (381f0c484), set as this task's preview, iteration posted.
  - each option in a list at 16, alone at 64 and in a grid at 96, at rest and selected; a control changes the accent between yellow and blue
  - looked at off screen in light and dark, in both accents; types check. Not looked at: the preview's own window, Files' own views, Linux
  - 3 and 4 are the same drawing at 16
  - changed since the coordinator's look: the back of a selected 3 or 4 is a deep shade of the accent instead of the ink on the accent, which would be white on blue
- 2026-12-26T11:49Z blocked: the owner's choice among the four folders (iteration in this task's thread)
- 2026-12-27T02:03Z unblocked
- 2026-12-27T02:13Z asked: Which of the four folder drawings? Withdrawn as it is asked: the owner answered it on the dock's task (T780), so it is written down here and closed.
- 2026-12-27T02:13Z answered: Said by the owner on T780, 2026-12-27, and copied here by the coordinator: "I don't like the folder icon itself. Get the Astra agent that worked on app icons to work on a folder icon to use in dock and in Files app (with special versions for documents, downloads, projects)." None of the four, then: the folder comes with T1907.
- 2026-12-27T03:30Z The owner chose a folder for the meantime, in T775's thread (2026-12-27T03:30Z), in their words:
  - "The 1 line folder is the best for now. We have another agent working on a richer icon."
  - so Files shows option 1, Line, until T1907's folder is chosen and in
  - its drawings at 16, 64 and 96 are on kit/t1128-folders, unchanged
  - the other remark of that message, the pill around a name in the icon view, is for Files' own agent
- 2026-12-28T02:39Z blocked: Waits for the owner's look at the folder icons (T1907); the kinds of file follow in the same style.
- 2026-12-28T13:22Z assigned: t224-icons
- 2026-12-28T13:22Z The owner wants an icon for each kind of file in the style of the new folders. On 2026-12-28, in T1907's thread: "Let's try also building an icon set for file types, because now it's jaring next to the lucide outlines."
  - This replaces what was said on 2026-12-27, that the kinds of file stay as they are.
- 2026-12-28T13:22Z unblocked
- 2026-12-28T13:22Z started
- 2026-12-28T13:38Z First round of the file icons is drawn, at cf24679bd on kit/t1128-file-icons. The sheet goes to the coordinator before the owner sees it.
  - Ten kinds: plain, text, PDF, image, video, audio, sheet, slides, code, archive. One sheet of paper on the folder's grid, with one pressed-in sign.
  - Three versions, which differ only in the sign's color: 1 gray, 2 the folder's accent, 3 a calm hue for each kind.
  - Each is drawn in a list and a grid like those of Files, and at 96, 64, 48, 40 and 16 beside two app icons and the folder, light and dark.
  - At 16 the two most alike are the archive and the plain sheet: 22 of 256 pixels differ clearly. Text and PDF differ in 27.
  - Compared with six public sets: a white sheet with a folded corner is common to several, and none that I saw has gray pressed-in signs.
- 2026-12-28T13:41Z preview: canvas kit/t1128-file-icons: File icons: 1 Gray signs; File icons: 2 Signs in the accent; File icons: 3 A color for each kind
- 2026-12-28T13:41Z asked: Which color should the signs on the new file icons have? The icons are white sheets of paper with one sign for the kind of file, made to stand beside the new folders. Open Preview shows all three. I would take gray: the folders stay the only color in the window, and the signs still tell the files apart. (1: Gray; 2: The folder's color; 3: A color for each kind)
- 2026-12-28T13:41Z The coordinator has seen the first round and said yes to showing it; it is posted, with the lean on 1, gray.
  - Our choice, for the owner to change: on a selected row the paper stays white with its own sign, and does not take the row's ink as the goal says.
  - 'app' is not a kind of its own, since an app has its own icon. A kind that has no drawing gets the plain sheet.
  - Meanwhile version 1 is built into the library's drawn icons, with the signs' color in one place, so that Files can show it (T2386).
- 2026-12-28T13:45Z Version 1 is in the library's drawn icons, at c206a677b on kit/t1128-file-icon-set, on top of the folder's branch.
  - Ten new names beside the folders: file (for any other), text, pdf, image, video, audio, sheet, slides, code, archive. The signs' color is one constant.
  - The folders' drawings are byte for byte the same as before. The files match the round's version 1: equal at 16, and at most 3 of 255 apart at 192 points.
  - 221 of 221 plain tests of the package pass; the four new ones each failed on a fault put back.
  - Looked at off screen, light and dark, at scale 2: right. The hosted job on Linux arm64 is started (run 52307815588).
  - The rules are in kit/design/file-icons.md, with the color of the signs written down as open.
- 2026-12-28T13:49Z The library's set (c206a677b) is in the 61st build, by the coordinator. The hosted job of its own still runs.
- 2026-12-28T13:52Z The hosted job is green at c206a677b (run 52307815588, Linux arm64): every package's tests, the four new ones among them, and the page at scale 1 and 2.
  - I looked at two of its four pictures, light at scale 1 and dark at scale 2: the same as on the Mac.
  - Now waiting for the owner's choice of the signs' color, and for the rows that show the icons (T2386).
- 2026-12-28T14:25Z Kit coordinator: on main in the 61st build (9b130f5b7): the kinds of file. The question of the color stays open for the owner; what is on main is the choice the task leans to.
- 2026-12-28T16:06Z The set is on main, unchanged since c206a677b. Still waiting for the owner's choice of the signs' color; no answer yet.
- 2026-12-31T01:45Z answered: option 3 (A color for each kind); Provided some feedback.
- 2026-12-31T01:46Z The owner, 2026-12-31 01:45Z, chose a color for each kind: "Color for each kind looks good. I would try that and then depending on how it feels to use I'll tweak further. Good start!"
  - "For icons in the small list, I think the icons could be a little bit bigger (take more of the item height)."
  - "When a folder is selected, there's a weird shadow artifact that shows up." and "When a file is selected, it has a weird outline. Probably same cause."
  - Next: kit/t1128-kinds, over the 83rd build.
- 2026-12-31T01:49Z kit/t1128-kinds started on the 83rd build; finding the cause of the selected-row shadow and outline, then color per kind and the list's size
- 2026-12-31T01:56Z Round on the size and the selected row ready for the coordinator: kit/t1128-kinds at 6856ac5884, canvas entry 'File icons: in a list'.
  - Cause, seen in the pixels: the drawings put dark tones around pale paper on an accent ground (the selected folder's back in the accent's deep shades; the file's edge, a 34% shade, turned olive).
  - Repaired in the two drawings; a hue for each kind; sizes 16, 18 and 20 to compare, 20 picked. Two existing tests still expect the old behaviour, to be changed once the look is settled.
- 2026-12-31T01:58Z In the column, names now sit as far from a drawn icon as in the list view (6 pt at 20); only lists with drawn icons move. kit/t1128-kinds pushed; checked off screen, light and dark.
- 2026-12-31T01:59Z preview: canvas kit/t1128-kinds: File icons: in a list
- 2026-12-31T01:59Z The look of step 1 is on kit/t1128-kinds (de66120198) and posted
  - the owner, 2026-12-31: "Color for each kind looks good. I would try that and then depending on how it feels to use I'll tweak further."
  - the cause of the shadow and the outline: dark edges drawn for a pale ground; on the accent they are pale tints now, and the folder has no ground shadow
  - after the word: the size as a constant, two old tests that expect the old drawing, thumbnails beside 20 pt icons, the change note, the cost measured
  - to know: the selected folder has 1.78:1 against the yellow, and less on a very light accent
