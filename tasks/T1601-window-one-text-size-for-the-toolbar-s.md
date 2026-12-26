---
id: T1601
title: Window: one text size for the toolbar's controls and the sidebar's rows
status: in-progress
owner: t1601-text-size
area: kit
created: 2026-12-26
updated: 2026-12-26T09:35Z
blocked: waiting for the owner's answer
waiting: the owner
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

## Done when

- [ ] The options side by side in whole windows of ours, light and dark, in a preview; the coordinator has looked at them
- [ ] The owner has chosen one
- [ ] The choice is in the library's one table of sizes, with its checks changed on purpose and green on both architectures and on macOS; every place that shows large controls (dialogs too) has been looked at
- [ ] An entry in kit/docs/changes.md, and the apps' coordinator told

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
