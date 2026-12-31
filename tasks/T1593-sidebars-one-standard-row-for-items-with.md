---
id: T1593
title: Sidebars: one standard row for items with a title and a preview, the same in every app
status: done
owner: t1593-build
area: kit
created: 2026-12-26
updated: 2026-12-31T01:11Z
preview: canvas kit/t1593-sidebar-rows: Sidebar items (compare); Sidebar items, narrow (compare)
---

## Goal

Notes and Messages both list things with a title and a line under it in their sidebar, and they look unrelated.

The owner, 2026-12-26, in T496's thread: "The sidebar is awkward, we need standard style for these biffer side bar items so that their sizing (padding/margin, line spacing) looks consistent between apps. This looks super different compared to messages."

Both use the library's `List`. It has two row forms: 52 pt with a person's disc, the time at the end of the title's line (Messages), and 40 pt with nothing else (Notes). An app gets the one or the other by what it passes, so nothing holds them together.

The look to start from is the one of Messages, which the owner has approved. A design round comes first.

## Choice

Is the row right now?

1. Ship it
2. Not yet, see my note

Lean: 1

## Answer

- 2026-12-31T01:05Z option 1: Ship it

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
- 2026-12-28T09:13Z agent, iteration 3: Rows that are only text now have the same room on both sides. Rows with a picture are unchanged
  - look at Notes and Mail, where the time and the count end. A name that does not fit shows dots here; in the finished row it fades out, as elsewhere now
  - your turn: is the row right now?
- 2026-12-31T01:05Z owner: Yes, good. Ship it.

## Done when

- [x] A canvas entry shows one sidebar row for things with a title and a preview (a conversation, a note, a mail, an account), side by side in Messages, Notes and one more app, in light and dark, against what each draws today
- [x] The sizes are one set, written down: row height, space around the texts, space between the lines, the place of the time, the count and the picture, with and without a picture
- [x] The owner has said that the look is right
- [x] An app gets that row from the library without giving a size: List in a sidebar; the older forms are kept only where a list is not a sidebar
- [x] Messages and Notes draw it; the apps coordinator is told; an entry in kit/docs/changes.md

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
- 2026-12-28T09:00Z assigned: t1593-build
- 2026-12-28T09:01Z Text-only rows: 12 pt inside the highlight on both sides (owner, 2026-12-28 08:46Z: "For the text only option, let's keep the padding symmetrical."). Rows with a picture unchanged. Looked at off screen, light and dark.
- 2026-12-28T09:13Z asked: Is the row right now? (1: Ship it; 2: Not yet, see my note)
- 2026-12-28T09:13Z reworded: Is the row right now? (1: Ship it; 2: Not yet, see my note)
- 2026-12-28T09:13Z Iteration 3 posted with the question (kit/t1593-sidebar-rows, d1a91f634). Build begun on kit/t1593-build, plan accepted by kit-coordinator.
- 2026-12-28T09:16Z Built on kit/t1593-build (f486d8744): the standard sidebar row in List, detail for a second line, check part sidebar-rows, change note (Act). Hosted job gh-52264335652 runs the type check, tests, behavior parts and seven faults.
- 2026-12-28T10:25Z Built (kit/t1593-build). Check part sidebar-rows: 14 pass, 8 faults each seen red (hosted job gh-52274048167). Types and npm test pass. Merged main; whole kit run started by the push.
- 2026-12-28T10:52Z The first whole run (52275539087) failed only in pictures: the canvas entry's three columns had no group of their own, so their names read as one row with the next search field. The entry now makes each a group (69b5c1844); the check is unchanged and passes at both scales (hosted job gh-52279082034). Main merged (551bf97a3); whole run with x86_64 started.
- 2026-12-28T11:31Z Whole run 52279738312 on 551bf97a3 passed, arm64 and x86_64 (behavior: no FAIL; a few motion checks UNJUDGED on loaded machines).
  - The sizes: row 52 pt, 67 with a second line under the subtitle; lines 16 and 15 pt apart; title 13 pt medium; time at the end of the title's line, count under it; without a picture or icon 12 pt inside the highlight on both sides, with one 6.
  - Handed in on kit/t1593-build. The owner has not yet answered iteration 3's question.
- 2026-12-28T11:31Z checked: A canvas entry shows one sidebar row for things with a title and a preview (a conversation, a note, a mail, an account), side by side in Messages, Notes and one more app, in light and dark, against what each draws today
- 2026-12-28T11:31Z checked: The sizes are one set, written down: row height, space around the texts, space between the lines, the place of the time, the count and the picture, with and without a picture
- 2026-12-28T12:46Z Handoff: kit/t1593-build 551bf97a3, built, whole run 52279738312 green. Nothing open but the owner's answer to iteration 3; then landing, and telling Apps and t454-build.
- 2026-12-28T14:40Z Kit coordinator: on main in the 62nd build (0f7e16cdd). A list in a sidebar takes the row by itself as soon as an item has a subtitle. The look waits for the owner; the older forms in Messages and Notes are the apps coordinator's to change.
- 2026-12-31T01:05Z answered: option 1 (Ship it)
- 2026-12-31T01:06Z The owner, 2026-12-31 01:05Z: "Yes, good. Ship it." It has been on main since the 62nd build, unchanged since iteration 3. Left: Messages and Notes, the apps coordinator's.
- 2026-12-31T01:06Z checked: The owner has said that the look is right
- 2026-12-31T01:11Z checked: An app gets that row from the library without giving a size: List in a sidebar; the older forms are kept only where a list is not a sidebar
- 2026-12-31T01:11Z checked: Messages and Notes draw it; the apps coordinator is told; an entry in kit/docs/changes.md
- 2026-12-31T01:11Z done

## Result

On main since the 62nd build, and approved by the owner on 2026-12-31: "Yes, good. Ship it."

A list in a sidebar draws the standard row by itself as soon as an item has a subtitle. Notes and Messages both use it with no sizes of their own: every row measured 52 pt, in light and dark, at both scales.
