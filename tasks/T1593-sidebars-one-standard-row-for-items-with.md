---
id: T1593
title: Sidebars: one standard row for items with a title and a preview, the same in every app
status: in-progress
owner: t1593-sidebar-rows
area: kit
created: 2026-12-26
updated: 2026-12-28T08:46Z
preview: canvas kit/t1593-sidebar-rows: Sidebar items (compare); Sidebar items, narrow (compare)
---

## Goal

Notes and Messages both list things with a title and a line under it in their sidebar, and they look unrelated.

The owner, 2026-12-26, in T496's thread: "The sidebar is awkward, we need standard style for these biffer side bar items so that their sizing (padding/margin, line spacing) looks consistent between apps. This looks super different compared to messages."

Both use the library's `List`. It has two row forms: 52 pt with a person's disc, the time at the end of the title's line (Messages), and 40 pt with nothing else (Notes). An app gets the one or the other by what it passes, so nothing holds them together.

The look to start from is the one of Messages, which the owner has approved. A design round comes first.

## Thread

- 2026-12-26T08:32Z agent, iteration 1: One row for sidebar items with a title and a preview: the same spacing in Messages, Notes and Mail, with or without a picture. Mail adds a second line, the start of the body.
  - Compare Today with Standard. In Messages, unread rows' text moved one pixel to line up with the rest.
  - your turn: is this the row, for all three? (Say if Mail should have one line only, or Notes two.)
- 2026-12-27T01:18Z owner: I think the first row can be a little more bold.
  - For the case without avatar: I think the text can have bigger padding on the left.
- 2026-12-27T01:18Z agent, state: seen
- 2026-12-27T01:19Z agent, state: working on both: bolder title, more room on the left without a picture
- 2026-12-27T01:19Z agent, iteration 2: The first line of each row is a little bolder (medium), in all three. Without a picture, the text starts 6 pt further in; the right edge is as before.
  - Also fixed: the switches at the top did not rebuild the rows in the window, so Today and the line counts looked wrong there. Close the preview and open it again.
  - your turn: better? Are the weight and the left space right?
- 2026-12-28T08:46Z owner: For the text only option, let's keep the padding symmetrical.

## Done when

- [ ] A canvas entry shows one sidebar row for things with a title and a preview (a conversation, a note, a mail, an account), side by side in Messages, Notes and one more app, in light and dark, against what each draws today
- [ ] The sizes are one set, written down: row height, space around the texts, space between the lines, the place of the time, the count and the picture, with and without a picture
- [ ] The owner has said that the look is right
- [ ] An app gets that row from the library without giving a size: List in a sidebar; the older forms are kept only where a list is not a sidebar
- [ ] Messages and Notes draw it; the apps coordinator is told; an entry in kit/docs/changes.md

## Log

- 2026-12-26T08:27Z assigned: t1593-sidebar-rows
- 2026-12-26T08:27Z Handed out as a design round: a preview first, TypeScript only.
- 2026-12-26T08:27Z started
- 2026-12-26T08:31Z Trial built on kit/t1593-sidebar-rows (c1fed6bfb): standard sidebar row 52 pt, and 67 pt with two preview lines; canvas entry 'Sidebar items (compare)' and its narrow form.
  - Type check passes; no checks and no run yet (design round). Pictures and numbers sent to the coordinator.
- 2026-12-26T08:32Z preview: canvas kit/t1593-sidebar-rows: Sidebar items (compare); Sidebar items, narrow (compare)
- 2026-12-26T08:32Z Iteration 1 posted (branch kit/t1593-sidebar-rows, c42801215), entries 'Sidebar items (compare)' and its narrow form.
  - Not in this round: at 200 pt wide, Messages names are cut short ('Maya Ok...'), as they are today.
- 2026-12-27T01:19Z Owner, 2026-12-27 01:18Z, in the thread:
  - "I think the first row can be a little more bold."
  - "For the case without avatar: I think the text can have bigger padding on the left."
  - Iteration 2: title weight medium; rows without a picture or icon start 12 pt inside the highlight instead of 6. The entry's lists are made again on a switch (a list makes its row once).
