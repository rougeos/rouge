---
id: T1601
title: Window: one text size for the toolbar's controls and the sidebar's rows
status: done
owner: t1601-text-size
area: kit
created: 2026-12-26
updated: 2026-12-27T05:42Z
preview: canvas kit/t1601-text-size: Window: text sizes (compare); Window: text sizes (compare): buttons and a select; Window: text sizes (compare): Messages; Window: text sizes (compare): a dialog; Window: text sizes (compare): German
---

## Goal

In our standard window the text in the toolbar's controls and the text in the sidebar's rows have one size.

Both are 28 pt high with a 16 pt icon today, but the toolbar's search field and buttons write at 14 pt and the sidebar's rows at 13 pt. The window's title and the table's rows are 13 pt too.

Owner, 2026-12-26, in the chat with the Kit coordinator: "Hmm... Yeah I don't love the text size difference. Get an agent on it to create side by side options, and give me a task with preview in my inbox."

This is a design round: the options are seen side by side in whole windows first, and checked and built for good after the owner's choice.

## Choice

Which text size do you want in our standard window?

Today the toolbar's text is 14 and the sidebar's is 13. The boxes are 28 high in all of them.

A makes title, toolbar, sidebar and table one size. B leaves the sidebar larger than the table beside it. C changes dialogs as well.

Open Preview shows them side by side. My pick and the coordinator's: A.

1. A: the toolbar's text at 13, as the sidebar and the table (dialogs keep 14)
2. B: the sidebar and the title at 14, as the toolbar
3. C: 13 everywhere, in dialogs too

Lean: 1

## Answer

- 2026-12-27T01:49Z wrote: I asked a question.

## Thread

- 2026-12-26T09:35Z agent, iteration 1: Text size in the toolbar and the sidebar: the options side by side, in our standard window, light and dark
  - press Open Preview; the switch at the top of the preview changes the window: Files, buttons and a select, Messages, a dialog, German
  - today the toolbar's text is 14 and the sidebar's 13; the boxes are 28 high in all of them
  - A makes title, toolbar, sidebar and table one size
  - B leaves the sidebar larger than the table beside it
  - C changes dialogs as well (see 'a dialog')
  - in German, only A shows the title 'Dokumente' in full
  - my pick: A
  - your turn: A, B or C, or what to change
- 2026-12-27T01:49Z owner: Let's standardize on 13. Including everywhere for large controls I suppose.
  - Does macOS have inputs/buttons at 14 anywhere?
- 2026-12-27T01:50Z agent: Not for buttons or fields: as far as I know, macOS writes them at 13 in regular and large alike (small is 11), and its standard text styles have no 14 at all. This is from Apple's documented sizes; I did not measure it today.
  - So 13 in every large control, dialogs too: that is C ('a dialog' in the preview shows it). Regular and small stay as they are.
  - One thing C as drawn leaves at 14: the sentence under a dialog's title, which is not a control. I would bring it to 13 as well; say if you would rather keep it.
- 2026-12-27T01:51Z owner: Yes. ok. Go for 13 everywhere then.
- 2026-12-27T01:51Z agent: Thank you: 13 in every large control and in the dialog's sentence. I am making it the default now and running the checks. The preview's compare entries go with that, so there is nothing more for you to look at there.

## Done when

- [x] The options side by side in whole windows of ours, light and dark, in a preview; the coordinator has looked at them
- [x] The owner has chosen one
- [x] The choice is in the library's one table of sizes, with its checks changed on purpose and green on both architectures and on macOS; every place that shows large controls (dialogs too) has been looked at
- [x] An entry in kit/docs/changes.md, and the apps' coordinator told

## Log

- 2026-12-26T09:20Z assigned: t1601-text-size
- 2026-12-26T09:21Z started
- 2026-12-26T09:22Z First pictures: Files window, Today, A, B and C side by side, light and dark, at scale 1 and 2, sent to kit-coordinator. Next: the other windows, a dialog, German, measured baselines.
- 2026-12-26T09:26Z Round built on kit/t1601-text-size (df431923d): five entries 'Window: text sizes (compare)…' (Files, buttons and a select, German, Messages, a dialog), unified windows.
  - At 2x in A the toolbar's and the sidebar's text have the same cap height and baseline in their 28 pt boxes; in German only A shows the title 'Dokumente' whole.
  - Agent's pick: A. Waiting for the coordinator to look before the preview is set.
  - Not verified: the caret's and the selection's height on a picture.
- 2026-12-26T09:35Z preview: canvas kit/t1601-text-size: Window: text sizes (compare); Window: text sizes (compare): buttons and a select; Window: text sizes (compare): Messages; Window: text sizes (compare): a dialog; Window: text sizes (compare): German
- 2026-12-26T09:35Z asked: Which text size do you want in our standard window? Today the toolbar's text is 14 and the sidebar's is 13. The boxes are 28 high in all of them. A makes title, toolbar, sidebar and table one size. B leaves the sidebar larger than the table beside it. C changes dialogs as well. Open Preview shows them side by side. My pick and the coordinator's: A. (1: A: the toolbar's text at 13, as the sidebar and the table (dialogs keep 14); 2: B: the sidebar and the title at 14, as the toolbar; 3: C: 13 everywhere, in dialogs too)
- 2026-12-26T09:35Z The coordinator looked at all five entries. Preview set, iteration 1 posted, the owner asked to choose A, B or C. Nothing else on the branch until the answer.
- 2026-12-27T01:49Z answered: I asked a question.
- 2026-12-27T01:50Z Owner, 2026-12-27, in the thread:
  - "Let's standardize on 13. Including everywhere for large controls I suppose. Does macOS have inputs/buttons at 14 anywhere?"
  - That is option C. Answered the question in the thread, and asked about the dialog's description (14, not a control). No change on the branch yet.
- 2026-12-27T01:51Z Design settled. Owner, 2026-12-27, in the thread: "Yes. ok. Go for 13 everywhere then."
  - Values: large controls 28 pt high as before, 16 pt icon, text 13 on a 16 pt line, lower 0.125; in dialogs too, and the dialog's description at 13. Regular and small unchanged.
  - Now: the default in scale.ts, the compare code and entries out, the checks, then the workflow.
- 2026-12-27T01:53Z Built on kit/t1601-text-size (337faa1f50): large is 13/16 with lower 0.125, the dialog's description 13, compare out, tokens.md, components.md, changes.md, two checks' numbers changed on purpose.
  - Four hosted jobs started (not a check): 52040723661, 52040729066, 52040734414, 52040740479.
- 2026-12-27T01:54Z Kit coordinator: Quick Look's 'no preview' sentence goes to 13 too (157d1715e); its heading stays; decision record D251 is the coordinator's. Waiting for the hosted jobs.
- 2026-12-27T02:22Z First hosted round (337faa1f50): behaviour parts 1152 PASS 0 FAIL 5 UNJUDGED (arm64), 1153 PASS 0 FAIL 4 UNJUDGED (x86_64), the UNJUDGED all the onblack menubar timing; unit and picture lines 1295 PASS 0 FAIL, but cap centring did not run (my job script stopped the session first).
  - Cap centring run alone: large at scale 1 read 0.4 pt, as regular does with the same 13 pt line; added to the check's known readings (9cfd0132e). Types, unit, pictures and cap centring running again on both architectures.
- 2026-12-27T02:35Z Hosted, not a check, both architectures: types, unit tests, component pictures and cap centring 1322 PASS 0 FAIL (52043828794, 52043835541; cap centring 54 measured, 0 failures); behaviour parts 0 FAIL (at 337faa1f50). Head 9cfd0132e. Waiting for the coordinator's word to merge main (after T862) before the whole run.
- 2026-12-27T03:31Z Merged main with the thirty-sixth (8a1052d86); one conflict in design/components.md, kept both changes (T862's placeholder color, the 13 pt). Hosted jobs on both architectures: 52050956983, 52050964130, 52050971295, 52050979128.
- 2026-12-27T03:59Z Handed in 8a1052d86. Hosted, not a check, arm64 and x86_64: types, unit, pictures, cap centring 1330 PASS 0 FAIL each; behaviour parts 1156/0 (5 UNJUDGED) and 1157/0 (4 UNJUDGED), the UNJUDGED all onblack menubar timing.
- 2026-12-27T05:42Z checked: The options side by side in whole windows of ours, light and dark, in a preview; the coordinator has looked at them
- 2026-12-27T05:42Z checked: The owner has chosen one
- 2026-12-27T05:42Z checked: The choice is in the library's one table of sizes, with its checks changed on purpose and green on both architectures and on macOS; every place that shows large controls (dialogs too) has been looked at
- 2026-12-27T05:42Z checked: An entry in kit/docs/changes.md, and the apps' coordinator told
- 2026-12-27T05:42Z done

## Result

On main with the thirty-seventh build (96affd929, D251).

Large controls write at 13 pt, as regular ones, in toolbars, dialogs, large lists and menus. A dialog's sentence does too.

- Green on both types of processor and on macOS.
- Not looked at by hand: the caret and the selection in a large field on a Mac.
- The line height of a dialog's sentence is T1612, with the owner.
