---
id: T887
title: Table — Explain a rejected name beside the inline editor
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T15:31Z
parent: T634
---

## Goal

In the Files rename sample, rename Book list.txt to Projects and press Return. A folder already uses that name. The field stays outlined, but the explanation is twelve rows away. On a short window it is easy to miss.

TableEdit exposes isInvalid. Files has no public way to put a message next to that field. Please support feedback attached to the editor without making Files guess a private test ID or calculate the position of a scrolled row. T634 has a generated example and T854 records the review.

## Done when

- [ ] Keep the duplicate name visible beside the field at 680 × 360. Preserve focus, the draft, keyboard actions and the positions of other rows.
- [ ] Check the top and bottom rows as the table scrolls. Clear the warning on correction, cancel or end of editing. Tell Apps how to use it in T634.

## Log

- 2026-12-23T15:28Z Keep the warning accessible while the editor has focus. In T634 the footer announced the conflict as a polite status. A passive overlay drawn next to the editor dropped the message from the accessibility tree in two placements. Check both the visible message and the announcement when a name is rejected.
- 2026-12-23T15:31Z started
- 2026-12-23T15:31Z The interface is proposed to the kit and apps coordinators and to Files' agent. Nothing is built.
  - An edit takes the reason as a text, error, in the place of isInvalid. The table draws it under the field, over the rows below, and moves nothing.
  - Under and not beside: beside, it covers the next column, and with a long name it runs out of the window.
  - The announcement was lost because an overlay that lets presses through is taken out of the accessibility tree. The table will keep a status of its own during the edit.
  - To prove first: the message follows its row in the same frame during a scroll; a second refusal of the same name is said again.
