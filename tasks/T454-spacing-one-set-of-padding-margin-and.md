---
id: T454
title: Spacing: one set of padding, margin and gap values and rules for the library and the apps
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-22
updated: 2026-12-28T15:53Z
preview: canvas kit/t454-spacing: Spacing review: buttons and fields; Spacing review: menu; Spacing review: a select and its list; Spacing review: Files' list; Spacing review: toolbars; Spacing review: panels and dialogs; Spacing review: lists; Spacing review: choices; Spacing review: feedback; Spacing: the recipes
---

## Goal

The owner, 2026-12-22, in the notifications round's thread (T203), for the coordinator:

"I think we should start work on standardizing the padding/margin options used throughout kit. Have the coordinator have a new task+agent for that. Things are all over the place right now."

So: one set of spacing values and named rules for the whole library and the apps built on it, in place of values chosen component by component.

Stage 1 is an audit and a proposal, not a change: which padding, margin and gap values are used today, where, and where the same kind of place uses different values; then a proposed scale and the rules that say which step a kind of place takes (a control's inset by size, a panel's padding, a list row, the gap between controls, between a label and its field, between sections, a window's edge).

Stage 2 applies it, after the owner has chosen, as a design round for what changes visibly.

## Choice

Spacing: the audit is done and a proposal is in the preview. Open Preview shows five real screens with a switch between today's spacing and three scales.

What was found: 24 different spacing values, and places of one kind that disagree (an icon to its label is anywhere from 3 to 12 pt; a dialog is 14 at the top and 16 at the sides).

Five choices, my pick first in each.

(1) The scale?
(a) 2, 4, 6, 8, 10, 12, 16, 20, 24, 32: covers 94% of today's uses as they are.
(b) The same without 10 and 20.
(c) 4, 8, 16, 24, 32 only.

(2) A dialog's edge?
(a) 20 pt, as macOS.
(b) 16 pt.

(3) Menus, whose icon spacing you tuned by hand (9 and 10 pt)?
(a) Keep them as a named exception.
(b) Put them on the scale (8 and 8).

(4) What a developer writes?
(a) Named places (gap between controls, a panel's inset, a row's inset), so two panels cannot disagree.
(b) The bare scale, with the rules in the docs.

(5) Toolbar items?
(a) 8 pt apart, equal to the toolbar's own inset.
(b) 10 pt, as today.

Nothing changes in any component until you choose. You can answer with five letters, or in the thread while looking.

1. a a a a a: the proposal as it is
2. My own five letters, in a note
3. Not yet: I will say more in the thread

Lean: 1

## Answer

- 2026-12-23T04:57Z option 3: Not yet: I will say more in the thread

## Thread

- 2026-12-22T08:34Z agent, iteration 1: The audit: 24 spacing values in 445 places of the library and the apps; 94% already sit on a ten-step scale, but places of one kind disagree (an icon to its label is 3 to 12 pt, a row's text 14 to 18 pt from its edge, a panel's padding 6 to 24).
  - Proposed, scale A: 2, 4, 6, 8, 10, 12, 16, 20, 24, 32, with a named step for each kind of place (row inset 10, panel 12, between controls 8, page and dialog edge 20, sections 24).
  - The switch at the top shows five screens (a window, a settings page, a dialog form, a menu, a list) in Today, A, B (no 10, no 20) and C (4, 8, 16, 24, 32). Only the spacing changes between them.
  - My pick is A: dialogs get macOS's 20 pt edge, toolbar items go 8 apart like the toolbar's own inset, and menus stay as you settled them.
  - Your turn: pick A, B or C, or tell me what to change in a screen.
- 2026-12-23T04:57Z owner: I tend to think that less is often beneficial when it comes to this, at least early on. Could you try expanding C with 12?
- 2026-12-23T05:08Z agent, iteration 2: Iteration 2: scale D, C with 12 (4, 8, 12, 16, 24, 32), is in the switch; the entry opens on it.
  - D holds 75% of today's spacing as it is (A 94%). Each screen now says under it what moves, in points.
  - What D cannot hold is shown, not hidden: the menu forced from your 10 and 9 onto 8 and 8; pages at 16 instead of 20 (the settings page moves most, its bottom 32 to 16).
  - Inside the controls (6 and 10 pt sides, a 6 pt icon gap, the 2 pt segmented track), D bends: the panel at the bottom right draws them today, rounded down and rounded up. I kept them as they are in every set.
  - Your turn: D or A? And under D, do the controls and the menu stay as exceptions?
- 2026-12-23T11:01Z owner: I don't understand why the margins for the dialog and settings page are lower with option D than with option A? Are they not 12? Are they 10 instead?
- 2026-12-23T11:02Z agent, state: reading your question about the edges; the answer and a D with a wider edge to compare, in a few minutes
- 2026-12-23T11:03Z agent, iteration 3: They are 16 in D and 20 in A, for both the dialog and the settings page. Neither 12 nor 10.
  - Why lower: 20 is not a step in D (4, 8, 12, 16, 24, 32), so the edge had to become 16 or 24. I chose 16, because dialogs have 16 today, and should have told you 24 was just as possible.
  - The 12 in D is for other places: inside panels and boxes, and between a form's fields.
  - New in the switch: "D, edge 24", at the end. Same six steps; only the edge of the dialog and the page changes, and the space above the dialog's buttons with it.
  - At 24, the settings page keeps the side margins it has today, and the dialog gets 8 pt more on each side. At 16, it is the other way round: the dialog keeps its sides, the page loses 8.
  - My pick is 24. Your turn: 16 or 24 for D's edge?
- 2026-12-23T13:04Z owner: In the setting panel, can you show grouped rows like we have in the settings prototype.
- 2026-12-23T13:04Z agent, state: on it: grouped rows in the settings screen, as in the settings prototype
- 2026-12-23T13:07Z agent, iteration 4: The settings page now shows grouped rows, as in the settings prototype: a title, rows on a rounded panel with hairlines, the label at the start and a small control at the end, a footnote.
  - Today there is the settings prototype's own spacing. The switch changes only the spacing, as on the other screens.
  - Inside the panels D changes one thing: a label and the description under it go from 2 pt apart to 0, because D has no 2. The panel's sides (12) and each row's top and bottom (8) are already on D.
  - Around the panels, D puts groups 24 apart (16 today) and a title 8 above its panel (6 today). The page's edge is 16 in "D: C with 12, edge 16" and 24 in "D, edge 24".
  - I moved the dialog and the menu under the window to make room. Close and reopen the preview if it was open before this.
  - Still yours to choose: D or A, and under D an edge of 16 or 24. My pick for the edge is 24: the panels keep the side margins they have today. Your turn.
- 2026-12-24T00:13Z owner: Alright. Let's keep the macOS steps for now. But let's start a review of all base controls to see where we can tighten and make more consistent use of padding/margin/spacing. Make me a proposal with side by side comparison.
- 2026-12-24T00:14Z agent, state: Read. Starting the review of the base controls.
- 2026-12-24T00:14Z owner: Also, we need a set of guidelines on where to use what spacing, so that designing agents just need to apply the recipes.
- 2026-12-24T00:36Z agent, iteration 5: Open Preview has two things now. "Spacing: the recipes" is one page that says which space goes where, for designing agents. The seven "Spacing review" entries draw each family of controls, today on the left and by the recipes on the right. "Show the spaces" at the top of each draws the spaces with their numbers: orange changes, blue stays. Start with "menus and lists": icons and names in the sidebar, the list and the table now start on the same two lines.
  - Two questions. (1) A dialog's edge: 16 on every side, or 20 as macOS? My pick is 16, the tighter one. Both are drawn in "panels and dialogs". (2) A menu's icon to its label: keep the 9 you settled, or 6 as in every other row? My pick is to keep 9. Both are in "menus and lists".
  - Most controls stay the same size or get tighter. Three grow: a list by 2 pt, a dialog with a short form by 10, a code view with a note by 4. A table's rows with pictures (T642) are left out, because they have their own round. Nothing in the library has changed yet; that starts after your yes.
- 2026-12-24T00:36Z agent, state: The review is ready to look at. Waiting for your answer.
- 2026-12-27T01:17Z owner: - Buttons and fields: The move from 9 to 8 works. The move from 7 to 4 I'm not so sure. Could we see the same with 6? Also, what does macOS do with textareas, so they have the same y padding that inputs have?
  - Segmented control: Okay for 8.
  - Sidebar and tablerow: Yes.
  - Menu: Let's try 8 maybe? Also, it would be cool if a menu item on top of a select would match its shape 100%. Check what the differences are.
  - Tables: That can work, but let's see it with the actual folders and images used in Files.
  - Panels and dialogs: yes for most changes. Let's go for 20pt for dialogs for now. After some use I'll decide if 16pt is better.
  - Let's bring the "tablerow with pictures" example too, so that we can really see everything. The other task is harder to judge in isolation.
- 2026-12-27T01:18Z agent, state: Read. Next: the text area at 6 with what macOS does, the menu at 8, a select against its menu item, and the table with Files' real folders and pictures.
- 2026-12-27T01:29Z agent, iteration 6: Your remarks are drawn. What you agreed to now says Agreed; the rest is for you to look at, in this order.
  - **Text area:** 6 pt is beside 4 and today's 7. I would take 6: a paragraph has more room, and three lines come out exactly as tall as a field and a select under it.
  - macOS: yes, a field with several lines has the same space above and below as a one-line one, 4 pt. The bare text view that apps put in a window has none; each app adds its own.
  - **Menu:** 8 pt from the icon to its label. I read your 8 as that space; tell me if you meant another.
  - **A select under its list:** at the regular size the row is 2 pt wider on each side and a little rounder than the select. At small it is 4 pt wider and much rounder. At large it already fits.
  - Proposed: the row takes the select's own sides and corner, so the shape is the same at every size. The orange line is the select.
  - Height and the label's place were already the same. The gray differs very slightly, because the list has another background.
  - **Files' list:** Files' own icons, columns and sample pictures, today and proposed.
  - **Dialogs:** 20 pt on every side, for now.
  - Questions:
  - 1. Text area: 6 or 4?
  - 2. Menu: does 8 after the icon stay? And should the rows' sides go from 10 to 8 as well, so that a menu's row and a select's are the same? I would do both; it is the third drawing.
  - 3. The select's row and Files' list: good as drawn?
  - 4. You did not mention the toolbars page: 8 pt between the items instead of 10. Is that a yes?
- 2026-12-28T08:51Z owner: Go for proposed option (6pt).
- 2026-12-28T09:00Z agent: Settled, and being built: everything as drawn in iteration 6, with 6 above and below in a text area. We read your yes as one for the whole drawing. So also: 8 in menus, after the icon and at the sides; a select's row in the select's own shape; Files' list as drawn; 8 between toolbar items. If you meant the text area alone, say so here.

## Done when

- [x] An inventory, measured from the code: each spacing value in use, how many times, in which components, and the places of one kind that disagree.
- [ ] A proposal in kit/docs/proposals/: the scale, the named rules, what each component would change by, and a canvas entry that compares today's and the proposed spacing on real screens; the owner's choice asked in the task.
- [ ] After the owner's answer: the scale and rules in the tokens and in kit/docs/component-style.md, components and apps moved to them, a check that refuses a value outside the scale; pictures read; an entry in kit/docs/changes.md. Checked by the coordinator and on main.

## Log

- 2026-12-22T08:14Z started: Started stage 1 only: the audit and the proposal, on branch kit/t454-spacing in its own worktree. No component changes.
- 2026-12-22T08:21Z Inventory measured from the code (a script under build/, not tracked): 1,790 Tiwi declarations read, in the library, kit/apps and the Rust tiwi! blocks.
  - Padding, margin and gap: 443 uses in the library and the apps, 23 distinct values; 1,025 uses and 39 values with the canvas entries.
  - By value (library and apps): 8 pt 106, 12 pt 90, 4 pt 70, 16 pt 42, 6 pt 40, 10 pt 24, 2 pt 17; off the 4 pt grid: 14 (9), 18 (4), 3, 13, 22, 1 (2 each), 7, 9 (1 each).
  - Grouped by kind of place by hand (11 kinds, 343 of the 443 uses): the disagreement is in the places, not in the values. Examples: an icon to its label is 3, 4, 6, 8, 9, 10 or 12 pt; a row's text starts 14 (menu), 16 (list, sidebar) or 18 pt (table) from its edge; a panel's padding is 6, 8, 12, 14, 16 or 24.
  - Named spacing values work today: the theme's --spacing-<name> gives p-<name>, gap-<name> in the TypeScript resolver (tried) and the Rust one (read in its source).
- 2026-12-22T08:21Z checked: An inventory, measured from the code: each spacing value in use, how many times, in which components, and the places of one kind that disagree.
- 2026-12-22T08:34Z preview: canvas kit/t454-spacing: Spacing: one scale (compare)
- 2026-12-22T08:34Z Proposal written and pushed on kit/t454-spacing (commit 26ce49ae): kit/docs/proposals/spacing.md, and the canvas entry 'Spacing: one scale (compare)' in kit/apps/prototypes/spacing/.
  - The pick, scale A: 2, 4, 6, 8, 10, 12, 16, 20, 24, 32 (94% of today's uses already on it), with 14 named places (gap-icon, gap-controls, gap-fields, inset-row, inset-panel, inset-page and so on). Alternatives B (no 10, no 20) and C (4, 8, 16, 24, 32).
  - Under A the library barely moves: dialogs to a 20 pt edge, toolbar items 10 to 8 apart, the table's text 18 to 16 from its edge, list ends 3 to 4; the sidebar keeps its pixels; menus stay as settled (T337).
  - The entry switches five copied screens (a window, a settings page, a dialog form, a menu, a list) between Today, A, B and C; no component's default changes. Pictures read at scale 1, light and dark, for all four sets.
  - Named spacing tokens work in the theme today (--spacing-<name>), tried in the TypeScript resolver.
- 2026-12-22T08:34Z checked: An inventory, measured from the code: each spacing value in use, how many times, in which components, and the places of one kind that disagree.
- 2026-12-22T08:34Z Correction to the first count: after the parser also read Tiwi bases with a type parameter (TemplateList<Rec>), the library and the apps have 445 spacing uses and 24 values (the proposal has the corrected numbers).
- 2026-12-22T08:35Z Stage 1 is done (the agent's message, 2026-12-22T08:34Z; proposal kit/docs/proposals/spacing.md and a compare entry on kit/t454-spacing 26ce49ae; no component changed).
  - Measured: 445 spacing uses in the library and the apps, 24 different values; 94% already sit on a scale of ten steps. The disorder is by kind of place: an icon to its label is 3, 4, 6, 8, 9, 10 or 12 pt; a row's text starts 14 pt from the edge in a menu, 16 in a list or sidebar, 18 in a table; a panel's padding runs from 6 to 24; a window's or page's edge from 12 to 32; a dialog is 14 at the top and 16 at the sides.
  - Proposed: one scale (2, 4, 6, 8, 10, 12, 16, 20, 24, 32) and 14 named places a developer writes instead of a number (the gap between an icon and its label, between controls, between fields, between sections; a row's inset; a panel's, a page's, a toolbar's). A check refuses a value off the scale, with the few measured exceptions named.
  - What would change most visibly: a dialog's edge 14/16 to 20 and its body gap 8 to 12; toolbar items 10 to 8 apart; a table's text 18 to 16 from the edge.
  - The coordinator looked at the compare entry's render (light): a window with toolbar, sidebar and table, a settings page, a form in a dialog, a menu and a list, with a switch between today's spacing and scales A, B and C.
- 2026-12-22T08:35Z asked: Spacing: the audit is done and a proposal is in the preview. Open Preview shows five real screens with a switch between today's spacing and three scales. What was found: 24 different spacing values, and places of one kind that disagree (an icon to its label is anywhere from 3 to 12 pt; a dialog is 14 at the top and 16 at the sides). Five choices, my pick first in each. (1) The scale? (a) 2, 4, 6, 8, 10, 12, 16, 20, 24, 32: covers 94% of today's uses as they are. (b) The same without 10 and 20. (c) 4, 8, 16, 24, 32 only. (2) A dialog's edge? (a) 20 pt, as macOS. (b) 16 pt. (3) Menus, whose icon spacing you tuned by hand (9 and 10 pt)? (a) Keep them as a named exception. (b) Put them on the scale (8 and 8). (4) What a developer writes? (a) Named places (gap between controls, a panel's inset, a row's inset), so two panels cannot disagree. (b) The bare scale, with the rules in the docs. (5) Toolbar items? (a) 8 pt apart, equal to the toolbar's own inset. (b) 10 pt, as today. Nothing changes in any component until you choose. You can answer with five letters, or in the thread while looking. (1: a a a a a: the proposal as it is; 2: My own five letters, in a note; 3: Not yet: I will say more in the thread)
- 2026-12-22T08:38Z The Rust resolver (the one tiwi! uses) takes named spacing tokens as the TypeScript one does: run once on the Mac with a throwaway crate under build/ that adds --spacing-panel: 12px and --spacing-inset-regular: 8px to the theme.
  - p-panel, gap-panel, px-inset-regular and ms-panel resolve to the same style objects in both resolvers (ms gives ml, the core's left, as everywhere); an unknown name is refused in both.
  - So named places need no new feature in the style system, on either side.
- 2026-12-22T08:53Z Branch run 51011990595 on 26ce49ae passed: build, compositor, conformance, unit-pictures and behaviour 1 to 3 (arm64). x86_64 and macOS were not run (nothing architecture-specific changed). Stage 1 done; stage 2 waits for the owner's choice.
- 2026-12-23T04:57Z answered: option 3 (Not yet: I will say more in the thread)
- 2026-12-23T04:58Z The owner answered, 2026-12-23T04:57Z: option 3, "Not yet: I will say more in the thread", and in the thread: "I tend to think that less is often beneficial when it comes to this, at least early on. Could you try expanding C with 12?"
  - The coordinator woke the spacing agent: a scale D (4, 8, 12, 16, 24, 32) joins the switch beside Today, A, B and C, with what it cannot express shown per screen, on the latest main.
- 2026-12-23T04:58Z The owner's answer, 2026-12-23T04:57Z: option 3, "Not yet: I will say more in the thread".
  - The owner, in the thread, the same minute: "I tend to think that less is often beneficial when it comes to this, at least early on. Could you try expanding C with 12?"
  - Next: scale D (4, 8, 12, 16, 24, 32) added to the compare entry beside Today, A, B and C, with what D cannot express shown, worst cases included.
- 2026-12-23T05:08Z Iteration 2 pushed on kit/t454-spacing (0f033d377, [skip ci]), after merging main.
  - Scale D (4, 8, 12, 16, 24, 32) is in the compare entry beside Today, A, B and C; the entry opens on D.
  - Measured on the merged tree: D holds 322 of 432 uses (75%), A 406 (94%). Of D's 110 misses, 84 are 2, 6, 10 and 20 pt.
  - Under each screen, a line says what moves against today. The largest under D: the settings page's edge, 24, 20, 32 to 16.
  - What D cannot hold is drawn too: the menu forced from T337's 10 and 9 onto 8 and 8; the controls' 6 and 10 (kept as an exception in every set), rounded down and rounded up; the segmented track 2 to 0 or 4.
  - Pictures read at scale 1, light and dark, for all five sets. The proposal has a new section 4a.
- 2026-12-23T05:08Z preview: canvas kit/t454-spacing: Spacing: one scale (compare)
- 2026-12-23T06:32Z Correction to iteration 2 (pushed as 85f60aed3 on kit/t454-spacing, [skip ci]).
  - The count called 'on the merged tree' was the one of 2026-12-22: the script had not written its new file. Counted again: 482 uses, 23 values. D holds 352 of 474 (74%), A 447 (94%), B 416 (88%), C 257 (54%). Of D's 122 misses, 95 are 2, 6, 10 and 20 pt.
  - Two places move more than 4 pt under D, not one: a page's edge (up to -16) and the space between sections (+8, the same in A and B).
  - Under B, C and D the selection in a sidebar, list or table is 2 pt wider on each side: not 'the same pixels', as the entry said for B's sidebar.
  - The entry: captions corrected, C's dialog caption no longer cut off, the panel on the controls shown under D only. All five sets read again, light and dark.
- 2026-12-23T11:03Z The owner, in the thread, 2026-12-23T11:01Z: "I don't understand why the margins for the dialog and settings page are lower with option D than with option A? Are they not 12? Are they 10 instead?"
  - Answered: 16 in D, 20 in A (measured in the pictures). D has no 20, so the edge is 16 or 24; the entry had shown only 16.
  - Iteration 3 (e8a31f71a on kit/t454-spacing, [skip ci]): the switch has "D, edge 24" beside D. Pictures of it read, light and dark. The proposal shows both and now picks 24.
  - Nothing is settled yet: the scale and the edge wait for the owner.
- 2026-12-23T11:34Z Took the canvas fix from main (T674: a zoomed page scrolls to its edges) into the branch, fb6d2b9b4, as the coordinator asked. The preview window was closed; the next Open Preview has it.
- 2026-12-23T13:04Z The owner, in the thread, 2026-12-23T13:04Z: "In the setting panel, can you show grouped rows like we have in the settings prototype."
- 2026-12-23T13:07Z The owner's request of 13:04Z is in the compare entry: the settings page shows grouped rows, as in the settings prototype (T372). Commit d83b470b1 on kit/t454-spacing.
  - The rows are copies under the prototype's folder; no component and nothing of T372's branch changed. 'Today' there is the prototype's own spacing, with the page's edge from the Tasks app's details pane.
  - On D: a panel's sides (12) and a row's top and bottom (8) stay. Groups go 16 to 24 apart, a title to its panel 6 to 8, a label to its description 2 to 0, because D has no 2.
  - The dialog and the menu now sit under the window, so that all five screens fit the entry.
  - Checked: types, the structure check, 7 entries rendered with 0 failed, every set's picture read in light and dark. This also covers the canvas's zoom fix taken from main, not rendered until now. No workflow run ([skip ci]).
- 2026-12-23T14:50Z On it again after the restart; listeners running. Iteration 4 waits for the owner. Meanwhile I work on T862.
- 2026-12-24T00:14Z The owner, in the thread, 2026-12-24T00:13Z: "Alright. Let's keep the macOS steps for now. But let's start a review of all base controls to see where we can tighten and make more consistent use of padding/margin/spacing. Make me a proposal with side by side comparison."
  - So the scale is A, which the entry calls "macOS steps": 2, 4, 6, 8, 10, 12, 16, 20, 24, 32. Scale D is not taken.
  - Next, a new proposal: every base control's spacing on main as it is now, beside a tightened and more consistent one, in the canvas. No component changes until the owner has answered it.
- 2026-12-24T00:14Z The owner, in the thread, 2026-12-24T00:14Z: "Also, we need a set of guidelines on where to use what spacing, so that designing agents just need to apply the recipes."
  - Both requests are one piece of work: the review gives the values, the recipes say which place takes which. The recipes come as a document and as a page in the canvas.
  - Main is merged into kit/t454-spacing, so the review reads the controls as they are now.
- 2026-12-24T00:16Z The coordinator's plan for this piece (00:15Z):
  - The recipes first, on one page: each place with one value and one line that says why. The review is then only whether each control follows them.
  - Side by side, today left and proposed right, one entry a family: buttons and fields, choices, menus and lists, tables, panels and dialogs, feedback. A switch, off by default, draws the spaces in color with their numbers.
  - For each control, what it loses in height and width. Never under the control heights or the smallest hit area.
  - The menu's paddings are settled (T337): shown as a question if a recipe gives another number. T545, T822 and T951 are new parts, given the recipe and not redrawn. T642 and T887 touch the table's rows: drawn as they stand, or left out and named.
- 2026-12-24T00:33Z The recipes and the review of the base controls are drawn, on kit/t454-spacing at 2ba86ce1f.
  - Recipes: 16 places, one page in the canvas, and the same table in kit/docs/spacing.md.
  - Review: seven entries, one a family, today beside proposed, with a switch that draws the spaces (off at first). The list of changes is in kit/docs/proposals/spacing-controls.md.
  - Checked: types, the structure check, 17 entries rendered off screen with 0 failed. Eight copies match the library pixel by pixel, light and dark.
  - Not checked: the switch was not pressed (both its states were rendered), nothing on Linux, no workflow run.
  - Two questions for the owner: a dialog's edge at 20 or 16, a menu's icon to label at 9 or 6.
  - Next: the coordinator reads it, then the iteration goes in the thread.
- 2026-12-24T00:33Z preview: canvas kit/t454-spacing: Spacing: the recipes; Spacing review: buttons and fields; Spacing review: choices; Spacing review: menus and lists; Spacing review: tables; Spacing review: panels and dialogs; Spacing review: toolbars; Spacing review: feedback
- 2026-12-24T00:34Z The coordinator read the review (#8809): to post in the thread after four changes.
  - The dialog: 16 on every side is proposed, 20 is drawn beside it as the other answer. In the recipes a dialog is 16, a page 20.
  - The menu's 6 is named "Or", because keeping 9 is the pick.
  - Pictures: no dialog's shadow on its neighbor's face; the numbers above the toolbar not cut.
- 2026-12-24T00:36Z Iteration posted in the thread, on kit/t454-spacing at 159a4a981, with the coordinator's four changes in.
  - 17 entries rendered again, 0 failed, and the pictures read. The eight copies still match the library pixel by pixel.
  - Waiting for the owner: a dialog's edge (16 or 20), a menu's icon to its label (9 or 6), and the recipes as a whole.
  - After the yes, in this order (the coordinator, #8809): the names in the theme and the check that refuses other numbers, then the controls family by family, each with its pictures before and after.
- 2026-12-26T10:03Z A place the recipes do not have: a grid of tiles (large icons over their names). Found while reviewing the dock's folder for T780.
  - It has two users so far, Files' large icons (T777) and the folder that opens from the dock (T780), and neither look is settled with the owner.
  - A row goes into the table once one of them is. Nothing changes in what the owner is looking at now.
- 2026-12-27T01:18Z The owner answered in the thread, 2026-12-27T01:17Z, in their words:
  - Buttons and fields: "The move from 9 to 8 works. The move from 7 to 4 I'm not so sure. Could we see the same with 6? Also, what does macOS do with textareas, so they have the same y padding that inputs have?"
  - Segmented control: "Okay for 8."
  - Sidebar and tablerow: "Yes."
  - Menu: "Let's try 8 maybe? Also, it would be cool if a menu item on top of a select would match its shape 100%. Check what the differences are."
  - Tables: "That can work, but let's see it with the actual folders and images used in Files."
  - Panels and dialogs: "yes for most changes. Let's go for 20pt for dialogs for now. After some use I'll decide if 16pt is better."
  - "Let's bring the "tablerow with pictures" example too, so that we can really see everything. The other task is harder to judge in isolation."
  - Settled by it: a field's text at 8, the segmented control at 8, the rows of sidebar and list, a dialog's edge at 20 for now, and most of the panels' changes.
  - Next iteration: the text area at 6 beside 4, what macOS does, the menu at 8, a select against the menu item over it, the table with Files' folders and pictures (T642's).
- 2026-12-27T01:29Z preview: canvas kit/t454-spacing: Spacing review: buttons and fields; Spacing review: menu; Spacing review: a select and its list; Spacing review: Files' list; Spacing review: toolbars; Spacing review: panels and dialogs; Spacing review: lists; Spacing review: choices; Spacing review: feedback; Spacing: the recipes
- 2026-12-27T01:29Z The owner's remarks are drawn, 90527ff3a on kit/t454-spacing, with main merged (0807b25d5).
  - Text area: 7 today, 6 (proposed) and 4, side by side. AppKit, asked through its public calls on macOS 27.2 with no window: a field of one line has its text 4 pt from the top, the same field with three lines 4 pt from the top and the bottom. A bare text view has 0.
  - Menu: 8 from the icon to its label, and beside it 8 at the rows' sides too, as a question.
  - A select under its list, at three sizes. The row is 4 pt wider a side at small and 2 at regular, and its corner is 10 at every size where the select's are 7, 9 and 10. Large already fits. Proposed: the row takes the select's sides and corner.
  - Files' list: Files' own icons, columns and sample pictures (T775, T1133), today and proposed.
  - Dialog at 20. What the owner agreed to says Agreed.
  - Checked: types, structure check, 25 entries drawn at scales 1 and 2 in light and dark. Field, text area, segments, sidebar, list, table, toolbar, code view and Files' list are the library's to the pixel. The open select is too at scale 2 (within 2 of 255); at scale 1 its labels fall on other pixels.
  - Not checked: the preview's own window, the switch pressed, Linux. Toolbars had no answer from the owner and still say Proposed.
- 2026-12-28T09:00Z assigned: t454-build
- 2026-12-28T09:01Z started
- 2026-12-28T09:01Z t454-build started on branch kit/t454-build from main f528fc8d2. Reading the review branch and today's controls before the plan.
- 2026-12-28T09:15Z Land A on kit/t454-build, pushed: 5f3a19bab (names in the theme, kit/docs/spacing.md, the recipes canvas entry, the check with its list of what is not moved) and 46f7c7573 (field text where a button's is, text area 6, segment labels 8 from the edge). The check was seen red on a p-3.5 put in and on a stale list line. Hosted job gh-52264114128 runs types, npm test and before/after pictures.
- 2026-12-28T09:24Z Land A: job gh-52264114128 green (types; npm test 2905 pass, 0 fail). Before/after sheet sent to kit-coordinator; the whole run waits for their go. Behaviour parts not run yet.
- 2026-12-28T09:53Z kit-coordinator looked at the sheet of land A (right) and gave go: the whole kit run of 46f7c7573 (arm64, x86_64, macOS) started. T1612 (dialog line height 19, owner 2026-12-28) assigned to me, to land with the dialogs' spacing.
- 2026-12-28T09:54Z Family 3 (menu and select) built on kit/t454-menu, 11307ff74 (on top of land A). Hosted job gh-52270413586 runs types, npm test, before/after pictures and the menu behaviour parts. Land A's whole run (52270176801) still going.
- 2026-12-28T10:43Z Land A handed to the coordinator: 46f7c7573, run 52270176801 passed on arm64, x86_64 and macOS; its UNJUDGED and KNOWN lines are not about spaces. It goes with T1900.
- 2026-12-28T10:45Z Menus: before/after sheets sent to the coordinator; kit/t454-menu 4072a3bd9 (main merged); whole run started. Dialogs next, on kit/t454-dialog, with T1612.
- 2026-12-28T10:47Z Dialogs family built on kit/t454-dialog 125915711 with T1612's line of 19 (gaps 10, 14, 18 as in its preview; edge 20). Asked the coordinator whether 14 and 18 stay. Hosted job gh-52278865686 running. Menus' whole run going.
- 2026-12-28T11:24Z Menus handed to the coordinator: kit/t454-menu 4072a3bd9, run 52278618433 passed on arm64, x86_64 and macOS; dark and menus over color looked at. Lands after land A.
- 2026-12-28T11:28Z Dialogs with T1612 (10, 12, 20; line 19): hosted job gh-52282066497 green, old sources red; sheets sent to the coordinator; whole run of kit/t454-dialog started.
- 2026-12-28T12:47Z Branches kit/t454-build (46f7c7573), -menu (4072a3bd9), -dialog (7fddfa5bf) passed their whole runs; -toolbar (8be07a7b1) run 52297802409 running.
  - Left: land in that order, then list, table and sidebar after T1593.
- 2026-12-28T13:05Z On main with the 57th build (2c45c37ea): one set of steps, and fields, menus and dialogs follow it. The toolbar is the next piece, kit/t454-toolbar.
- 2026-12-28T14:13Z Kit coordinator: landed on main in the 60th build (e8093fffa). Main's 59th run passed on both processors but for one line that is not of this task (os.surface.field.focus-first, x86_64).
- 2026-12-28T15:53Z Kit coordinator: the scale, the rules (kit/docs/spacing.md) and the check that refuses other values are on main; buttons, fields, menus, dialogs and the toolbar follow them.
  - Left, by the check's own list: lists, table and sidebar (5 places), and Kit's own apps (about 10). Nobody works on it tonight: the desktop on the test PC comes first. It goes to the next free agent after the 65th build.
- 2026-12-28T15:53Z assigned: kit-coordinator
